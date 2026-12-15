//! Compile a source for one configuration: evaluate every directive against
//! a fact set and produce the deliverable's text.
//!
//! Passes, in the order the standard fixes: blocks → rows → level-column
//! tables → inline → clean-up. A block that does not apply leaves a stub
//! (`number`, `title`) or nothing (`none`); a row is kept, dropped, or
//! stubbed in a cell; a table under `TABLE · columns: level` keeps its first
//! column, columns without a level name, and the configuration's level
//! column. Stub wordings and levels come from the settings. The compiler
//! fails closed: any error in the source, in the fact set, or during
//! evaluation stops it, and nothing is produced.

use super::analyze::{self, heading, head_line, item, level_in, split_cells, BlockNode, BlockRole, Node, TokenRole};
use super::anchor::strip_anchors;
use super::diag::Diagnostic;
use super::expr::{Facts, Value};
use super::lex::{self, Directive, Keyword, LineKind, Stub, Token};
use super::settings::Settings;
use super::sort;
use super::vocab::Vocabulary;
use crate::source::{self, Layout};
use crate::t;

/// What [`compile`] needs besides the source and the facts.
#[derive(Default, Clone, Copy)]
pub struct CompileOptions<'a> {
    /// The project's vocabulary: when given, the fact set is validated
    /// against it (missing, extra, mistyped facts are errors) and every name
    /// in the source must belong to it.
    pub vocabulary: Option<&'a Vocabulary>,
    /// The project's settings (stub wordings, levels, constants); `None`
    /// is "no settings file".
    pub settings: Option<&'a Settings>,
}

/// A compiled deliverable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compiled {
    /// The deliverable's text (LF line endings, one final newline).
    pub text: String,
    /// Stubs left by blocks and rows that do not apply.
    pub stubs: usize,
}

/// Compile `source` for the configuration described by `facts`.
pub fn compile(source: &str, facts: &Facts, opts: &CompileOptions) -> Result<Compiled, Vec<Diagnostic>> {
    let (text, stubs) = project(source, facts, opts)?;
    let text = cleanup(&text);
    if let Some(no) = leftover_line(&text) {
        return Err(vec![Diagnostic::new(
            "IMD-603",
            no,
            t!(
                "po kompilacji w tekście (poza kodem) została dyrektywa albo jej nawias; wynik odrzucony",
                "after compilation a directive or its bracket is left in the text (outside code); the result is rejected"
            ),
        )]);
    }
    Ok(Compiled { text, stubs })
}

/// Self-check of a compiled text: the 1-based line of the first leftover
/// bracket or 🔀 line outside code, if any.
pub(crate) fn leftover_line(text: &str) -> Option<usize> {
    let layout = Layout::of(text);
    source::lines(text).iter().enumerate().find_map(|(i, l)| {
        let lead = l.text.len() - l.text.trim_start().len();
        if layout.is_block_excluded(l.start + lead) {
            return None;
        }
        let bracket = l.text.char_indices().any(|(k, c)| (c == '⟦' || c == '⟧') && !layout.is_code(l.start + k));
        let note = l.text[lead..]
            .strip_prefix('>')
            .is_some_and(|r| r.trim_start().starts_with(lex::DIRECTIVE_EMOJI));
        (bracket || note).then_some(i + 1)
    })
}

/// The passes without the final clean-up: the text exactly as the passes
/// leave it (LF line endings), plus the number of stubs. Exposed so a
/// project with its own post-processing can run it before [`cleanup`].
pub fn project(source: &str, facts: &Facts, opts: &CompileOptions) -> Result<(String, usize), Vec<Diagnostic>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    // Line endings are normalised first: the deliverable is LF text.
    let normalized;
    let source = if source.contains('\r') {
        normalized = source.replace("\r\n", "\n");
        normalized.as_str()
    } else {
        source
    };

    let scan = lex::scan(source);
    let analysis = analyze::analyze(&scan, opts.vocabulary, opts.settings);
    let mut problems: Vec<Diagnostic> =
        scan.diagnostics.iter().chain(&analysis.diagnostics).filter(|d| d.is_error()).cloned().collect();
    if let Some(v) = opts.vocabulary {
        problems.extend(v.validate(facts, opts.settings));
    }
    if !problems.is_empty() {
        sort(&mut problems);
        return Err(problems);
    }

    let settings = Settings::or_none(opts.settings);
    let mut ev = Evaluator { facts, settings, errors: Vec::new(), stubs: 0 };

    // Pass 1: blocks.
    let mut lines: Vec<Out> = Vec::new();
    ev.blocks(&scan, &analysis.tree, &mut lines);

    // Pass 2: rows.
    let mut rowed: Vec<Out> = Vec::with_capacity(lines.len());
    for line in lines {
        match line {
            Out::Source(i) => match row_token(&scan, &analysis.token_roles, i) {
                Some(d) => {
                    if let Some(text) = ev.row(&scan, i, d) {
                        rowed.push(Out::Text(text));
                    }
                }
                None => rowed.push(Out::Source(i)),
            },
            other => rowed.push(other),
        }
    }

    // Pass 3: level-column tables.
    let text_of = |o: &Out| -> String {
        match o {
            Out::Source(i) => scan.lines[*i].text.to_string(),
            Out::Text(t) => t.clone(),
        }
    };
    let mut tabled: Vec<String> = Vec::with_capacity(rowed.len());
    let mut k = 0;
    while k < rowed.len() {
        let table = match rowed[k] {
            Out::Source(i) if analysis.block_roles[i] == Some(BlockRole::Table) => analyze::block_directive(&scan.kinds[i]),
            _ => None,
        };
        let Some(directive) = table else {
            tabled.push(text_of(&rowed[k]));
            k += 1;
            continue;
        };
        k += 1;
        while k < rowed.len() && text_of(&rowed[k]).trim().is_empty() {
            k += 1;
        }
        let mut table = Vec::new();
        while k < rowed.len() && text_of(&rowed[k]).trim_start().starts_with('|') {
            table.push(text_of(&rowed[k]));
            k += 1;
        }
        match ev.level(directive) {
            Some(level) => tabled.extend(project_level_columns(&table, &level, &settings.levels)),
            None => tabled.extend(table),
        }
    }

    // Pass 4: inline directives, on the text the earlier passes produced.
    let mut joined = tabled.join("\n");
    if source.ends_with('\n') {
        joined.push('\n');
    }
    let inter = lex::scan(&joined);
    let mut out = String::with_capacity(joined.len());
    for (line, kind) in inter.lines.iter().zip(&inter.kinds) {
        match kind {
            LineKind::Text { tokens } if tokens.iter().any(|t| matches!(t, Token::Directive(_))) => {
                out.push_str(&ev.inline(line.text, tokens));
            }
            _ => out.push_str(line.text),
        }
        out.push_str(line.ending);
    }

    if !ev.errors.is_empty() {
        sort(&mut ev.errors);
        ev.errors.dedup();
        return Err(ev.errors);
    }
    Ok((out, ev.stubs))
}

/// A line of the text being compiled: still the source line, or rewritten.
enum Out {
    Source(usize),
    Text(String),
}

/// The well-placed row directive of source line `i`, if any.
fn row_token<'a>(scan: &'a lex::Scan, roles: &[Vec<TokenRole>], i: usize) -> Option<&'a Directive> {
    let LineKind::Text { tokens } = &scan.kinds[i] else { return None };
    tokens.iter().zip(&roles[i]).find_map(|(t, r)| match (t, r) {
        (Token::Directive(d), TokenRole::Row) => Some(d),
        _ => None,
    })
}

struct Evaluator<'a> {
    facts: &'a Facts,
    settings: &'a Settings,
    errors: Vec<Diagnostic>,
    stubs: usize,
}

impl Evaluator<'_> {
    /// Evaluate a directive's condition; an evaluation error is recorded
    /// and counts as false (the compilation fails anyway).
    fn eval(&mut self, d: &Directive) -> bool {
        let Some(e) = &d.expr else { return false };
        match e.eval(self.facts, &self.settings.levels) {
            Ok(b) => b,
            Err(err) => {
                self.errors.push(err.diagnostic(d.line, &d.expr_text, &self.settings.levels));
                false
            }
        }
    }

    /// The configuration's level, read by the TABLE directive `d` from the
    /// level fact of the settings.
    fn level(&mut self, d: &Directive) -> Option<String> {
        // Without levels the source is already rejected (IMD-308).
        let fact = self.settings.level_fact.as_deref()?;
        match self.facts.get(fact) {
            Some(Value::Text(t)) => Some(t.clone()),
            other => {
                let why = match other {
                    None => t!("brak faktu „{fact}”", "the fact “{fact}” is missing"),
                    Some(_) => t!("fakt „{fact}” nie jest tekstem", "the fact “{fact}” is not a text"),
                };
                let table = d.word();
                self.errors.push(Diagnostic::new(
                    "IMD-503",
                    0,
                    t!(
                        "dyrektywa {table} czyta Poziom konfiguracji z faktu „{fact}”: {why}",
                        "the {table} directive reads the configuration's level from the fact “{fact}”: {why}"
                    ),
                ));
                None
            }
        }
    }

    /// Pass 1: the first true branch, else the ELSE branch, else the stub.
    fn blocks(&mut self, scan: &lex::Scan, nodes: &[Node], out: &mut Vec<Out>) {
        for node in nodes {
            match node {
                Node::Line(i) => out.push(Out::Source(*i)),
                Node::Block(b) => {
                    let mut chosen: Option<&[Node]> = None;
                    for (line, children) in &b.branches {
                        let d = analyze::block_directive(&scan.kinds[*line]).expect("branch line is a block line");
                        if self.eval(d) {
                            chosen = Some(children);
                            break;
                        }
                    }
                    if chosen.is_none() {
                        chosen = b.otherwise.as_ref().map(|(_, c)| c.as_slice());
                    }
                    match chosen {
                        Some(children) => self.blocks(scan, children, out),
                        None => {
                            let stub = make_stub(scan, b, self.settings.stub_block(b.lang));
                            if !stub.is_empty() {
                                self.stubs += 1;
                            }
                            out.extend(stub.into_iter().map(Out::Text));
                        }
                    }
                }
            }
        }
    }

    /// Pass 2: a row that applies loses its directive; one that does not
    /// is dropped (`none`, the default) or stubbed in a cell.
    fn row(&mut self, scan: &lex::Scan, i: usize, d: &Directive) -> Option<String> {
        let text = scan.lines[i].text;
        // The directive goes together with the whitespace after it.
        let after = text[d.span.end..].trim_start();
        let clean = format!("{}{}", &text[..d.span.start], after).replace("|  ", "| ");
        if self.eval(d) {
            return Some(clean);
        }
        let keep = match d.stub {
            Some(Stub::Number) => 1,
            Some(Stub::Title) => 2,
            _ => return None,
        };
        // A stub carries no anchor (see `make_stub`).
        let cells_text = strip_anchors(&clean);
        let cells = split_cells(&cells_text);
        let keep = if keep == 2 && cells.len() > 2 { 2 } else { 1 };
        let mut row: Vec<&str> = cells.iter().take(keep).copied().collect();
        row.push(self.settings.stub_cell(d.lang));
        row.extend(std::iter::repeat_n("", cells.len().saturating_sub(keep + 1)));
        self.stubs += 1;
        Some(join_row(&row))
    }

    /// Pass 4: inline groups, left to right with a stack; a fragment is kept
    /// only when every open condition above it is true.
    fn inline(&mut self, line: &str, tokens: &[Token]) -> String {
        // Stack entries: [parent active, a branch already taken, this branch active].
        let mut stack: Vec<(bool, bool, bool)> = Vec::new();
        let mut out = String::with_capacity(line.len());
        let mut pos = 0;
        let active = |s: &[(bool, bool, bool)]| s.iter().all(|e| e.2);
        for tok in tokens {
            let Token::Directive(d) = tok else { continue };
            if matches!(d.keyword, Keyword::Row | Keyword::Table) {
                continue;
            }
            if active(&stack) {
                out.push_str(&line[pos..d.span.start]);
            }
            pos = d.span.end;
            let parent = active(&stack);
            match d.keyword {
                Keyword::If => {
                    let ok = self.eval(d);
                    stack.push((parent, ok, ok));
                }
                Keyword::ElseIf => {
                    if let Some(top) = stack.last().copied() {
                        let ok = !top.1 && self.eval(d);
                        let last = stack.last_mut().unwrap();
                        last.2 = ok;
                        last.1 = top.1 || ok;
                    }
                }
                Keyword::Else => {
                    if let Some(top) = stack.last_mut() {
                        top.2 = !top.1;
                        top.1 = true;
                    }
                }
                Keyword::End => {
                    stack.pop();
                }
                Keyword::Row | Keyword::Table => unreachable!(),
            }
        }
        if active(&stack) {
            out.push_str(&line[pos..]);
        }
        out
    }
}

/// `| a | b |` from cells, as the reference generator writes rows.
fn join_row(cells: &[&str]) -> String {
    format!("| {} |", cells.join(" | "))
}

/// The stub of a block that does not apply: `number` keeps the unit's
/// designation, `title` the designation with the title, `none` nothing. A
/// stub carries no anchor (ITA-MD 1.1): the unit its directive removed is
/// no link target, so a link to it is printed as its words.
fn make_stub(scan: &lex::Scan, b: &BlockNode, sentence: &str) -> Vec<String> {
    if b.stub == Stub::None {
        return Vec::new();
    }
    let head = strip_anchors(&head_line(scan, &b.branches[0].1));
    if let Some((level, text)) = heading(&head) {
        let hashes = "#".repeat(level);
        let title = match (b.stub, heading_designation(text)) {
            (Stub::Number, Some(des)) => format!("{hashes} {des}"),
            _ => head.clone(),
        };
        return vec![title, String::new(), sentence.to_string()];
    }
    if let Some((indent, des, rest)) = item(&head) {
        let lead = if b.stub == Stub::Title { bold_lead(rest).map(|l| format!("{l} ")).unwrap_or_default() } else { String::new() };
        return vec![format!("{indent}{des} {lead}{sentence}")];
    }
    // No designation (IMD-602 stops this in a checked source).
    vec![format!("{}{sentence}", " ".repeat(b.indent))]
}

/// `^((?:§\s?)?[A-Z]?\d+[a-z]?(?:\.\d+)?\.?)(\s|$)`: the designation that
/// opens a heading's text (`S10.`, `§ 1a.`, `4.`, `S5.1`), if any.
pub(crate) fn heading_designation(text: &str) -> Option<&str> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let at = |k: usize| chars.get(k).map(|&(_, c)| c);
    let end_at = |k: usize| chars.get(k).map(|&(i, _)| i).unwrap_or(text.len());
    let ends_ok = |k: usize| at(k).is_none_or(char::is_whitespace);
    // Alternatives in the regex's (greedy-first) order.
    let mut prefixes = Vec::new();
    if at(0) == Some('§') {
        if at(1).is_some_and(char::is_whitespace) {
            prefixes.push(2);
        }
        prefixes.push(1);
    } else {
        prefixes.push(0);
    }
    for p in prefixes {
        let uppers: Vec<usize> = if at(p).is_some_and(|c| c.is_ascii_uppercase()) { vec![p + 1, p] } else { vec![p] };
        for u in uppers {
            let mut d = u;
            while at(d).is_some_and(|c| c.is_ascii_digit()) {
                d += 1;
            }
            if d == u {
                continue;
            }
            let lowers: Vec<usize> = if at(d).is_some_and(|c| c.is_ascii_lowercase()) { vec![d + 1, d] } else { vec![d] };
            for l in lowers {
                let mut subs = Vec::new();
                if at(l) == Some('.') && at(l + 1).is_some_and(|c| c.is_ascii_digit()) {
                    let mut s = l + 1;
                    while at(s).is_some_and(|c| c.is_ascii_digit()) {
                        s += 1;
                    }
                    subs.push(s);
                }
                subs.push(l);
                for s in subs {
                    let dots: Vec<usize> = if at(s) == Some('.') { vec![s + 1, s] } else { vec![s] };
                    for e in dots {
                        if ends_ok(e) {
                            return Some(&text[..end_at(e)]);
                        }
                    }
                }
            }
        }
    }
    None
}

/// `^(\*\*[^*]+\*\*)`: a bold label opening an item's text.
fn bold_lead(rest: &str) -> Option<&str> {
    let inner = rest.strip_prefix("**")?;
    let len = inner.find('*')?;
    (len > 0 && inner[len..].starts_with("**")).then(|| &rest[..len + 4])
}

/// Pass 3 on one table: keep column 0, columns without a level in the
/// header, and the column of `level`; drop rows whose own-level cell is
/// empty (`—`, `-`, `–`, optionally followed by a parenthesised note).
fn project_level_columns(table: &[String], level: &str, levels: &[String]) -> Vec<String> {
    if table.len() < 2 {
        return table.to_vec();
    }
    let header = split_cells(&table[0]);
    let keep: Vec<usize> = header
        .iter()
        .enumerate()
        .filter(|(idx, cell)| *idx == 0 || level_in(cell, levels).is_none_or(|l| l == level))
        .map(|(idx, _)| idx)
        .collect();
    let own = keep.iter().copied().find(|&k| k > 0 && level_in(header[k], levels).is_some());
    let pick = |cells: &[&str]| -> String {
        let row: Vec<&str> = keep.iter().map(|&k| cells.get(k).copied().unwrap_or("")).collect();
        join_row(&row)
    };
    let mut out = vec![pick(&header), pick(&split_cells(&table[1]))];
    for row in &table[2..] {
        let cells = split_cells(row);
        if let Some(o) = own {
            if cells.get(o).is_some_and(|c| is_empty_cell(c)) {
                continue;
            }
        }
        out.push(pick(&cells));
    }
    out
}

/// `^(—|-|–)(\s*\(.*\))?$`
fn is_empty_cell(cell: &str) -> bool {
    let Some(rest) = cell.strip_prefix(['—', '-', '–']) else { return false };
    let rest = rest.trim_start();
    rest.is_empty() || (rest.starts_with('(') && rest.ends_with(')'))
}

/// The standard clean-up after the passes (code blocks untouched):
///
/// * a horizontal rule `---` separated from the previous one only by blank
///   lines is dropped together with those lines (removed sections must not
///   leave rules stacked up);
/// * runs of empty lines become one empty line;
/// * leading and trailing whitespace and trailing rules are removed, and the
///   text ends with exactly one newline.
pub fn cleanup(text: &str) -> String {
    let layout = Layout::of(text);
    let lines = source::lines(text);
    let in_code = |l: &source::SourceLine| {
        let lead = l.text.len() - l.text.trim_start().len();
        layout.is_block_excluded(l.start + lead)
    };
    // Rules: drop `---` (plus the blank lines before it) when the previous
    // non-blank line is also `---` and at least one blank line separates them.
    let mut kept: Vec<(&str, bool)> = Vec::with_capacity(lines.len());
    for l in &lines {
        let code = in_code(l);
        if !code && l.text == "---" {
            let blanks = kept.iter().rev().take_while(|(t, c)| !c && t.trim().is_empty()).count();
            let before = kept.len() - blanks;
            if blanks > 0 && before > 0 && kept[before - 1] == ("---", false) {
                kept.truncate(before);
                continue;
            }
        }
        kept.push((l.text, code));
    }
    // Empty-line runs.
    let mut out_lines: Vec<&str> = Vec::with_capacity(kept.len());
    let mut prev_empty = false;
    for (t, code) in kept {
        let empty = !code && t.is_empty();
        if empty && prev_empty {
            continue;
        }
        prev_empty = empty;
        out_lines.push(t);
    }
    let mut s = out_lines.join("\n");
    s = s.trim().to_string();
    // Trailing rules (with the whitespace around them).
    loop {
        let trimmed = s.trim_end();
        match trimmed.rfind('\n') {
            Some(nl) if trimmed[nl + 1..].trim() == "---" => s = trimmed[..nl].to_string(),
            _ => break,
        }
    }
    let mut s = s.trim().to_string();
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{with_lang, Lang};
    use crate::itamd::parse_facts;

    const SETTINGS: &str = r#"{"standard": "ITA-MD 1.2", "levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}}"#;

    fn settings() -> Settings {
        Settings::parse(SETTINGS).unwrap()
    }

    fn facts(json: &str) -> Facts {
        parse_facts(json).unwrap()
    }

    fn run(src: &str, json: &str) -> String {
        let s = settings();
        compile(src, &facts(json), &CompileOptions { settings: Some(&s), ..Default::default() }).unwrap().text
    }

    fn run_without_settings(src: &str, json: &str) -> String {
        compile(src, &facts(json), &CompileOptions::default()).unwrap().text
    }

    fn fail(src: &str, json: &str) -> Vec<&'static str> {
        let s = settings();
        compile(src, &facts(json), &CompileOptions { settings: Some(&s), ..Default::default() })
            .unwrap_err()
            .iter()
            .map(|d| d.code)
            .collect()
    }

    /// `src` with every Polish keyword and option replaced by its English
    /// equivalent.
    fn english(src: &str) -> String {
        src.replace("ALBO JEŻELI", "ELSE IF")
            .replace("W PRZECIWNYM RAZIE", "ELSE")
            .replace("JEŻELI", "IF")
            .replace("KONIEC", "END")
            .replace("WIERSZ", "ROW")
            .replace("TABELA", "TABLE")
            .replace("zaślepka: numer", "stub: number")
            .replace("zaślepka: tytuł", "stub: title")
            .replace("zaślepka: brak", "stub: none")
            .replace("kolumny: poziom", "columns: level")
    }

    /// Both spellings compile to the same bytes (stubs come from settings
    /// here, so they do not depend on the directive's language).
    fn same_in_english(src: &str, json: &str) {
        let en = english(src);
        assert_ne!(en, src, "the example has keywords");
        let s = Settings::parse(
            r#"{"stubs": {"block": "Not offered.", "cell": "not offered"}, "levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}}"#,
        )
        .unwrap();
        let opts = CompileOptions { settings: Some(&s), ..Default::default() };
        let f = facts(json);
        assert_eq!(compile(&en, &f, &opts), compile(src, &f, &opts), "{src}");
    }

    #[test]
    fn test_first_true_branch_else_branch_else_stub() {
        let src = "> 🔀 ⟦JEŻELI plan == Premium⟧\n\n6. Premium.\n> 🔀 ⟦ALBO JEŻELI plan == Standard⟧\n\n6. Standard.\n> 🔀 ⟦W PRZECIWNYM RAZIE⟧\n\n6. Other.\n> 🔀 ⟦KONIEC⟧\n";
        assert_eq!(run(src, r#"{"plan": "Premium"}"#), "6. Premium.\n");
        assert_eq!(run(src, r#"{"plan": "Standard"}"#), "6. Standard.\n");
        assert_eq!(run(src, r#"{"plan": "Basic"}"#), "6. Other.\n");
        for plan in ["Premium", "Standard", "Basic"] {
            same_in_english(src, &format!(r#"{{"plan": "{plan}"}}"#));
        }
        let no_else = "> 🔀 ⟦JEŻELI plan == Premium⟧\n\n6. **Premium.** text\n> 🔀 ⟦KONIEC⟧\n";
        assert_eq!(run(no_else, r#"{"plan": "Basic"}"#), "6. Nie dotyczy.\n");
        assert_eq!(run(&english(no_else), r#"{"plan": "Basic"}"#), "6. Not applicable.\n");
    }

    #[test]
    fn test_stub_styles() {
        let item = |stub: &str| format!("> 🔀 ⟦JEŻELI express{stub}⟧\n\n   a. **Express delivery.** text\n> 🔀 ⟦KONIEC⟧\n\nAfter.\n");
        let f = r#"{"express": false}"#;
        assert_eq!(run(&item(""), f), "a. Nie dotyczy.\nAfter.\n");
        assert_eq!(run(&item(" · zaślepka: tytuł"), f), "a. **Express delivery.** Nie dotyczy.\nAfter.\n");
        assert_eq!(run(&item(" · zaślepka: brak"), f), "After.\n");
        assert_eq!(run(&english(&item(" · zaślepka: tytuł")), f), "a. **Express delivery.** Not applicable.\nAfter.\n");
        let head = |stub: &str| format!("Before.\n\n> 🔀 ⟦JEŻELI express{stub}⟧\n\n## S10. Express service\n\nText.\n> 🔀 ⟦KONIEC⟧\n\n\nAfter.\n");
        assert_eq!(run(&head(""), f), "Before.\n\n## S10.\n\nNie dotyczy.\n\nAfter.\n");
        assert_eq!(run(&head(" · zaślepka: tytuł"), f), "Before.\n\n## S10. Express service\n\nNie dotyczy.\n\nAfter.\n");
        assert_eq!(run(&english(&head("")), f), "Before.\n\n## S10.\n\nNot applicable.\n\nAfter.\n");
        for stub in ["", " · zaślepka: tytuł", " · zaślepka: brak"] {
            for x in ["true", "false"] {
                let f = format!(r#"{{"express": {x}}}"#);
                let s = Settings::parse(r#"{"stubs": {"block": "Not offered.", "cell": "not offered"}}"#).unwrap();
                let opts = CompileOptions { settings: Some(&s), ..Default::default() };
                let pl = compile(&head(stub), &facts(&f), &opts).unwrap().text;
                assert_eq!(compile(&english(&head(stub)), &facts(&f), &opts).unwrap().text, pl);
            }
        }
        let par = "### § 1a. Replacement\n";
        assert_eq!(heading_designation(&par[4..]), Some("§ 1a."));
    }

    #[test]
    fn test_stub_wording_from_settings_overrides_both_languages() {
        let s = Settings::parse(r#"{"stubs": {"block": "Not offered.", "cell": "not offered"}}"#).unwrap();
        let opts = CompileOptions { settings: Some(&s), ..Default::default() };
        let src = "> 🔀 ⟦JEŻELI express⟧\n\n6. x\n> 🔀 ⟦KONIEC⟧\n\n\n| Item | Price |\n|---|---|\n| ⟦ROW express · stub: number⟧Express | 5 |\n";
        let out = compile(src, &facts(r#"{"express": false}"#), &opts).unwrap();
        assert_eq!(out.text, "6. Not offered.\n\n| Item | Price |\n|---|---|\n| Express | not offered |\n");
        // Without settings: each stub in its own directive's language.
        let mixed = compile(src, &facts(r#"{"express": false}"#), &CompileOptions::default()).unwrap();
        assert_eq!(mixed.text, "6. Nie dotyczy.\n\n| Item | Price |\n|---|---|\n| Express | not applicable |\n");
    }

    #[test]
    fn test_anchors_stay_but_stubs_carry_none() {
        let f = r#"{"express": false}"#;
        let item = "> 🔀 ⟦IF express · stub: title⟧\n\n4. {#express} **Express delivery.** Next day.\n> 🔀 ⟦END⟧\n\n\nSee [express delivery](#express).\n";
        // The stub loses the anchor; the link stays in the text (the
        // renderer prints a link without its anchor as its words).
        assert_eq!(run(item, f), "4. **Express delivery.** Not applicable.\n\nSee [express delivery](#express).\n");
        assert_eq!(run(item, r#"{"express": true}"#), "4. {#express} **Express delivery.** Next day.\n\nSee [express delivery](#express).\n");
        let head = "> 🔀 ⟦IF express⟧\n\n## {#express} S3. Express\n\nText.\n> 🔀 ⟦END⟧\n";
        assert_eq!(run(head, f), "## S3.\n\nNot applicable.\n");
        let titled = "> 🔀 ⟦IF express · stub: title⟧\n\n## {#express} S3. Express\n\nText.\n> 🔀 ⟦END⟧\n";
        assert_eq!(run(titled, f), "## S3. Express\n\nNot applicable.\n");
        let row = "| Item | Price | Note |\n|---|---|---|\n| ⟦ROW express · stub: title⟧{#row-express} Express | 5 | x |\n";
        assert_eq!(run(row, f), "| Item | Price | Note |\n|---|---|---|\n| Express | 5 | not applicable |\n");
        assert_eq!(fail("{#a} x\n\n{#a} y\n", "{}"), ["IMD-801"]);
    }

    #[test]
    fn test_heading_designations() {
        for (t, d) in [
            ("S10. Express", Some("S10.")),
            ("§ 1a. X", Some("§ 1a.")),
            ("§1a. X", Some("§1a.")),
            ("4. Delivery", Some("4.")),
            ("S5.1 Weekends", Some("S5.1")),
            ("S16.3. Returns", Some("S16.3.")),
            ("12", Some("12")),
            ("Detailed sheets", None),
            ("1.2.3 x", None),
            ("Q5-A", None),
        ] {
            assert_eq!(heading_designation(t), d, "{t}");
        }
        assert_eq!(bold_lead("**F7** rest"), Some("**F7**"));
        assert_eq!(bold_lead("**** x"), None);
        assert_eq!(bold_lead("plain"), None);
    }

    #[test]
    fn test_rows() {
        let src = "| No. | Option | Fee |\n|---|---|---|\n| ⟦WIERSZ express · zaślepka: numer⟧**S5.1** | Express | +20% |\n| ⟦WIERSZ insured · zaślepka: tytuł⟧**S5.2** | Insurance | +5% |\n| ⟦WIERSZ insured⟧**S5.3** | Claims desk | 10 |\n";
        let all = run(src, r#"{"express": true, "insured": true}"#);
        assert_eq!(all, "| No. | Option | Fee |\n|---|---|---|\n| **S5.1** | Express | +20% |\n| **S5.2** | Insurance | +5% |\n| **S5.3** | Claims desk | 10 |\n");
        let none = run(src, r#"{"express": false, "insured": false}"#);
        assert_eq!(none, "| No. | Option | Fee |\n|---|---|---|\n| **S5.1** | nie dotyczy |  |\n| **S5.2** | Insurance | nie dotyczy |\n");
        assert_eq!(
            run(&english(src), r#"{"express": false, "insured": false}"#),
            "| No. | Option | Fee |\n|---|---|---|\n| **S5.1** | not applicable |  |\n| **S5.2** | Insurance | not applicable |\n"
        );
        same_in_english(src, r#"{"express": true, "insured": false}"#);
    }

    #[test]
    fn test_level_tables() {
        let src = "> 🔀 ⟦TABELA · kolumny: poziom⟧\n\n| Feature | **Basic plan** | **Standard plan** | **Premium plan** |\n|---|---|---|---|\n| Support | email | email | phone |\n| Backup | — | — | daily |\n| Audit | — (none) | — | yes |\n";
        assert_eq!(
            run(src, r#"{"plan": "Standard"}"#),
            "| Feature | **Standard plan** |\n| --- | --- |\n| Support | email |\n"
        );
        assert_eq!(
            run(src, r#"{"plan": "Premium"}"#),
            "| Feature | **Premium plan** |\n| --- | --- |\n| Support | phone |\n| Backup | daily |\n| Audit | yes |\n"
        );
        same_in_english(src, r#"{"plan": "Basic"}"#);
        assert_eq!(fail(src, "{}"), ["IMD-503"]);
        // No levels in the settings: the source is rejected.
        let err = compile(src, &facts(r#"{"plan": "Basic"}"#), &CompileOptions::default()).unwrap_err();
        assert_eq!(err.iter().map(|d| d.code).collect::<Vec<_>>(), ["IMD-308"]);
        with_lang(Lang::En, || {
            let e = fail(&english(src), r#"{"tier": "Basic"}"#);
            assert_eq!(e, ["IMD-503"]);
            let s = settings();
            let d = compile(&english(src), &facts("{}"), &CompileOptions { settings: Some(&s), ..Default::default() }).unwrap_err();
            assert_eq!(d[0].message, "the TABLE directive reads the configuration's level from the fact “plan”: the fact “plan” is missing");
        });
        with_lang(Lang::Pl, || {
            let s = settings();
            let d = compile(src, &facts("{}"), &CompileOptions { settings: Some(&s), ..Default::default() }).unwrap_err();
            assert_eq!(d[0].message, "dyrektywa TABELA czyta Poziom konfiguracji z faktu „plan”: brak faktu „plan”");
        });
    }

    #[test]
    fn test_inline() {
        let src = "Delivery ⟦JEŻELI plan >= Standard⟧takes one day with **tracking**⟦W PRZECIWNYM RAZIE⟧takes three days⟦KONIEC⟧.\n";
        assert_eq!(run(src, r#"{"plan": "Premium"}"#), "Delivery takes one day with **tracking**.\n");
        assert_eq!(run(src, r#"{"plan": "Basic"}"#), "Delivery takes three days.\n");
        let nested = "Support.⟦JEŻELI plan >= Standard⟧ By (⟦JEŻELI plan >= Premium⟧phone/email⟦W PRZECIWNYM RAZIE⟧email⟦KONIEC⟧).⟦KONIEC⟧\n";
        assert_eq!(run(nested, r#"{"plan": "Premium"}"#), "Support. By (phone/email).\n");
        assert_eq!(run(nested, r#"{"plan": "Standard"}"#), "Support. By (email).\n");
        assert_eq!(run(nested, r#"{"plan": "Basic"}"#), "Support.\n");
        let elif = "Parcels: ⟦JEŻELI delivery == Courier⟧1⟦ALBO JEŻELI delivery == Pickup⟧2⟦W PRZECIWNYM RAZIE⟧3+⟦KONIEC⟧.\n";
        assert_eq!(run(elif, r#"{"delivery": "Pickup"}"#), "Parcels: 2.\n");
        assert_eq!(run(elif, r#"{"delivery": ""}"#), "Parcels: 3+.\n");
        for (s, f) in [(src, r#"{"plan": "Basic"}"#), (nested, r#"{"plan": "Standard"}"#), (elif, r#"{"delivery": "Courier"}"#)] {
            same_in_english(s, f);
        }
        // Without settings logical and enum facts need no levels.
        assert_eq!(run_without_settings(elif, r#"{"delivery": "Courier"}"#), "Parcels: 1.\n");
    }

    #[test]
    fn test_pass_order_row_inside_false_block_disappears_with_it() {
        let src = "> 🔀 ⟦JEŻELI express⟧\n\n## S12. Fees\n\n| Plan | Fee |\n|---|---|\n| ⟦WIERSZ insured⟧Basic | 2 |\n> 🔀 ⟦KONIEC⟧\n\n\nEnd.\n";
        // `insured` is never read: the block is false first.
        assert_eq!(run(src, r#"{"express": false}"#), "## S12.\n\nNie dotyczy.\n\nEnd.\n");
        assert_eq!(fail(src, r#"{"express": true}"#), ["IMD-503"]);
    }

    #[test]
    fn test_fail_closed() {
        // Source errors stop compilation before any evaluation.
        assert_eq!(fail("> 🔀 ⟦JEŻELI a⟧\n\ntext\n", r#"{"a": true}"#), ["IMD-101"]);
        assert_eq!(fail("> 🔀 ⟦JEŻELI a⟧\n\nA plain paragraph.\n> 🔀 ⟦KONIEC⟧\n", r#"{"a": true}"#), ["IMD-602"]);
        assert_eq!(fail("a ⟦JEŻELI x⟧b⟦KONIEC⟧\n", "{}"), ["IMD-503"]);
        assert_eq!(fail("a ⟦JEŻELI x > Basic⟧b⟦KONIEC⟧\n", r#"{"x": "Courier"}"#), ["IMD-604"]);
        // Order comparisons without levels are rejected before evaluation.
        let e = compile("a ⟦IF x > Basic⟧b⟦END⟧\n", &facts(r#"{"x": "Basic"}"#), &CompileOptions::default()).unwrap_err();
        assert_eq!(e.iter().map(|d| d.code).collect::<Vec<_>>(), ["IMD-403"]);
        // With a vocabulary the fact set itself is validated.
        let v = Vocabulary::parse(r#"{"standard": "ITA-MD 1.2", "facts": {"express": {"type": "boolean"}}}"#).unwrap();
        let err = compile("a\n", &facts(r#"{"express": "yes", "x": true}"#), &CompileOptions { vocabulary: Some(&v), settings: None }).unwrap_err();
        assert_eq!(err.iter().map(|d| d.code).collect::<Vec<_>>(), ["IMD-504", "IMD-505"]);
        // A level fact without levels in the settings: the vocabulary is rejected.
        let v = Vocabulary::parse(r#"{"standard": "ITA-MD 1.2", "facts": {"plan": {"type": "level"}}}"#).unwrap();
        let err = compile("a\n", &facts(r#"{"plan": "Basic"}"#), &CompileOptions { vocabulary: Some(&v), settings: None }).unwrap_err();
        assert_eq!(err.iter().map(|d| d.code).collect::<Vec<_>>(), ["IMD-501", "IMD-505"]);
        let s = settings();
        assert!(compile("a\n", &facts(r#"{"plan": "Basic"}"#), &CompileOptions { vocabulary: Some(&v), settings: Some(&s) }).is_ok());
    }

    #[test]
    fn test_layout_equals_source_without_directives() {
        let src = "Before.\n\n> 🔀 ⟦JEŻELI express · zaślepka: brak⟧\n\nMiddle.\n> 🔀 ⟦KONIEC⟧\n\n\nAfter.\n";
        assert_eq!(run(src, r#"{"express": true}"#), "Before.\n\nMiddle.\n\nAfter.\n");
        assert_eq!(run(src, r#"{"express": false}"#), "Before.\n\nAfter.\n");
        same_in_english(src, r#"{"express": true}"#);
        same_in_english(src, r#"{"express": false}"#);
    }

    #[test]
    fn test_leftover_self_check() {
        assert_eq!(leftover_line("a\nb ⟦ c\n"), Some(2));
        assert_eq!(leftover_line("> 🔀 x\n"), Some(1));
        assert_eq!(leftover_line("`⟦x⟧`\n\n```\n> 🔀 ⟦KONIEC⟧\n```\n"), None);
    }

    #[test]
    fn test_cleanup() {
        assert_eq!(cleanup("\n\na\n\n\n\nb\n---\n\n---\n\nc\n\n---\n\n"), "a\n\nb\n---\n\nc\n");
        assert_eq!(cleanup("x\n---\n---\ny"), "x\n---\n---\ny\n"); // adjacent rules are not merged
        assert_eq!(cleanup("```\na\n\n\n\nb\n```\n"), "```\na\n\n\n\nb\n```\n");
    }

    #[test]
    fn test_crlf_and_code_untouched() {
        let src = "a ⟦JEŻELI express⟧b⟦KONIEC⟧\r\n\r\n```\n⟦JEŻELI express⟧ in an example\n```\r\n";
        assert_eq!(run(src, r#"{"express": false}"#), "a \n\n```\n⟦JEŻELI express⟧ in an example\n```\n");
    }

    #[test]
    fn test_stub_count() {
        let src = "> 🔀 ⟦JEŻELI express⟧\n\n6. x\n> 🔀 ⟦KONIEC⟧\n\n| P | Q |\n|---|---|\n| ⟦WIERSZ express · zaślepka: numer⟧a | b |\n";
        let c = compile(src, &facts(r#"{"express": false}"#), &CompileOptions::default()).unwrap();
        assert_eq!(c.stubs, 2);
    }
}
