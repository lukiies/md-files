//! Structure: pair block directives into blocks (a tree, as a compiler sees
//! it), pair inline directives into groups, check where row and table
//! directives stand, check expressions, units of stubbed blocks, anchors,
//! and leftovers of the provisional HTML markers.

use super::anchor;
use super::diag::Diagnostic;
use super::expr;
use super::lex::{self, Directive, Keyword, LineKind, Scan, Stub, Token};
use super::settings::Settings;
use super::vocab::Vocabulary;
use crate::i18n::Lang;
use crate::t;

/// The part a block directive line plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlockRole {
    /// Opens block `id` (its first branch).
    Open(usize),
    /// Starts another branch of block `id` (ELSE IF, ELSE).
    Branch(usize),
    /// Closes block `id`.
    Close(usize),
    /// A TABLE line.
    Table,
    /// Part of a structurally broken block (reported).
    Unmatched,
}

/// The part an inline token plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenRole {
    Open,
    Branch,
    Close,
    /// A well-placed row directive.
    Row,
    /// Not usable: lexically bad, misplaced, or in a broken group.
    Broken,
}

/// A node of the block tree: a source line (by index) or a block.
#[derive(Debug, Clone)]
pub(crate) enum Node {
    Line(usize),
    Block(BlockNode),
}

/// One conditional block.
#[derive(Debug, Clone)]
pub(crate) struct BlockNode {
    /// Line index of the IF line.
    pub open: usize,
    /// Indentation of the IF line (bytes of spaces).
    pub indent: usize,
    /// The stub style of the block (first branch's option, default number).
    pub stub: Stub,
    /// The language of the IF keyword (the language of a default stub).
    pub lang: Lang,
    /// IF and ELSE IF branches: the directive line and the content.
    pub branches: Vec<(usize, Vec<Node>)>,
    /// The ELSE branch, if any.
    pub otherwise: Option<(usize, Vec<Node>)>,
    /// Line index of the END line (`None` while unclosed).
    pub close: Option<usize>,
}

impl BlockNode {
    fn target(&mut self) -> &mut Vec<Node> {
        match &mut self.otherwise {
            Some((_, nodes)) => nodes,
            None => &mut self.branches.last_mut().unwrap().1,
        }
    }
}

/// Counts shown by viewers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    /// Block directives (IF … END).
    pub blocks: usize,
    /// Inline directive groups.
    pub inline: usize,
    /// Row directives.
    pub rows: usize,
    /// Table directives.
    pub tables: usize,
}

impl Stats {
    /// True if the source holds any directive at all.
    pub fn any(&self) -> bool {
        self.blocks + self.inline + self.rows + self.tables > 0
    }
}

pub(crate) struct Analysis {
    pub block_roles: Vec<Option<BlockRole>>,
    pub token_roles: Vec<Vec<TokenRole>>,
    pub tree: Vec<Node>,
    pub stats: Stats,
    pub diagnostics: Vec<Diagnostic>,
}

/// The directive of a block line, if `kind` is one.
pub(crate) fn block_directive(kind: &LineKind) -> Option<&Directive> {
    match kind {
        LineKind::Block { directive, .. } => Some(directive),
        _ => None,
    }
}

pub(crate) fn analyze(scan: &Scan, vocab: Option<&Vocabulary>, settings: Option<&Settings>) -> Analysis {
    let n = scan.lines.len();
    let mut diags = Vec::new();
    let mut block_roles: Vec<Option<BlockRole>> = vec![None; n];
    let mut stats = Stats::default();

    // ---- blocks: roles, tree, structure errors ---------------------------
    let mut root: Vec<Node> = Vec::new();
    let mut stack: Vec<(usize, BlockNode)> = Vec::new(); // (block id, node)
    let mut next_id = 0;
    let mut skip_blank = false;
    let mut branch_lines: Vec<Vec<usize>> = Vec::new(); // per block id: lines with roles to undo if unclosed
    for (idx, (line, kind)) in scan.lines.iter().zip(&scan.kinds).enumerate() {
        if std::mem::take(&mut skip_blank) && line.is_blank() {
            continue;
        }
        let (indent, d) = match kind {
            LineKind::Block { indent, directive, .. } => (*indent, directive),
            _ => {
                push_node(&mut root, &mut stack, Node::Line(idx));
                continue;
            }
        };
        let no = idx + 1;
        let (word, if_word) = (d.word(), d.other(Keyword::If));
        match d.keyword {
            Keyword::Table => {
                block_roles[idx] = Some(BlockRole::Table);
                stats.tables += 1;
                push_node(&mut root, &mut stack, Node::Line(idx));
                continue;
            }
            Keyword::If => {
                let id = next_id;
                next_id += 1;
                stats.blocks += 1;
                block_roles[idx] = Some(BlockRole::Open(id));
                branch_lines.push(vec![idx]);
                let stub = d.stub.unwrap_or(Stub::Number);
                stack.push((
                    id,
                    BlockNode {
                        open: idx,
                        indent,
                        stub,
                        lang: d.lang,
                        branches: vec![(idx, Vec::new())],
                        otherwise: None,
                        close: None,
                    },
                ));
            }
            Keyword::ElseIf | Keyword::Else => {
                let Some((id, top)) = stack.last_mut() else {
                    diags.push(Diagnostic::new(
                        "IMD-103",
                        no,
                        t!(
                            "{word} poza blokiem: brak otwartego ⟦{if_word}⟧ w linii blokowej",
                            "{word} outside a block: no open ⟦{if_word}⟧ on a block line"
                        ),
                    ));
                    block_roles[idx] = Some(BlockRole::Unmatched);
                    skip_blank = true;
                    continue;
                };
                if top.otherwise.is_some() {
                    let (else_word, from) = (d.other(Keyword::Else), top.open + 1);
                    diags.push(Diagnostic::new(
                        "IMD-104",
                        no,
                        t!(
                            "{word} po ⟦{else_word}⟧ bloku z linii {from}; gałąź „w przeciwnym razie” jest ostatnia",
                            "{word} after ⟦{else_word}⟧ of the block from line {from}; the “else” branch is the last one"
                        ),
                    ));
                    block_roles[idx] = Some(BlockRole::Unmatched);
                    skip_blank = true;
                    continue;
                }
                if indent != top.indent {
                    diags.push(indent_warning(d, indent, top));
                }
                block_roles[idx] = Some(BlockRole::Branch(*id));
                branch_lines[*id].push(idx);
                if d.keyword == Keyword::ElseIf {
                    top.branches.push((idx, Vec::new()));
                } else {
                    top.otherwise = Some((idx, Vec::new()));
                }
            }
            Keyword::End => {
                let Some((id, mut top)) = stack.pop() else {
                    diags.push(Diagnostic::new(
                        "IMD-102",
                        no,
                        t!(
                            "⟦{word}⟧ bez otwartego ⟦{if_word}⟧ w linii blokowej",
                            "⟦{word}⟧ without an open ⟦{if_word}⟧ on a block line"
                        ),
                    ));
                    block_roles[idx] = Some(BlockRole::Unmatched);
                    skip_blank = true;
                    continue;
                };
                if indent != top.indent {
                    diags.push(indent_warning(d, indent, &top));
                }
                block_roles[idx] = Some(BlockRole::Close(id));
                top.close = Some(idx);
                push_node(&mut root, &mut stack, Node::Block(top));
            }
            Keyword::Row => unreachable!("row directives are never block lines"),
        }
        skip_blank = true;
    }
    while let Some((id, top)) = stack.pop() {
        let (if_word, end_word) = (Keyword::If.word_in(top.lang), Keyword::End.word_in(top.lang));
        diags.push(Diagnostic::new(
            "IMD-101",
            top.open + 1,
            t!(
                "⟦{if_word}⟧ bez ⟦{end_word}⟧: blok nie jest zamknięty do końca pliku",
                "⟦{if_word}⟧ without ⟦{end_word}⟧: the block is not closed before the end of the file"
            ),
        ));
        for &l in &branch_lines[id] {
            block_roles[l] = Some(BlockRole::Unmatched);
        }
        push_node(&mut root, &mut stack, Node::Block(top));
    }

    // ---- the blank line after every block line, and TABLE targets --------
    for idx in 0..n {
        let Some(d) = block_directive(&scan.kinds[idx]) else { continue };
        let no = idx + 1;
        if idx + 1 < n && !scan.lines[idx + 1].is_blank() {
            let raw = &d.raw;
            diags.push(Diagnostic::new(
                "IMD-105",
                no,
                t!(
                    "po linii {raw} musi stać pusta linia (bez niej następna linia wejdzie do cytatu, a kompilator usunie nie tę linię)",
                    "a blank line must follow the line {raw} (without it the next line joins the quote, and the compiler would remove the wrong line)"
                ),
            ));
        }
        if d.keyword == Keyword::Table {
            check_table_target(scan, idx, d, Settings::or_none(settings), &mut diags);
        }
    }

    // ---- inline groups and row directives --------------------------------
    let mut token_roles: Vec<Vec<TokenRole>> = Vec::with_capacity(n);
    for idx in 0..n {
        let LineKind::Text { tokens } = &scan.kinds[idx] else {
            token_roles.push(Vec::new());
            continue;
        };
        let (roles, groups, rows) = inline_roles(scan, idx, tokens, &mut diags);
        stats.inline += groups;
        stats.rows += rows;
        token_roles.push(roles);
    }

    // ---- expressions and the vocabulary under the settings ---------------
    for (idx, kind) in scan.kinds.iter().enumerate() {
        let mut check = |d: &Directive| {
            if let Some(e) = &d.expr {
                expr::check(e, vocab, settings, idx + 1, &mut diags);
            }
        };
        match kind {
            LineKind::Block { directive, .. } => check(directive),
            LineKind::Text { tokens } => tokens.iter().for_each(|t| {
                if let Token::Directive(d) = t {
                    check(d)
                }
            }),
            _ => {}
        }
    }
    if let Some(v) = vocab {
        diags.extend(v.check_settings(settings));
    }

    // ---- units of stubbed blocks -----------------------------------------
    check_units(scan, &root, &mut diags);

    // ---- anchors -----------------------------------------------------------
    // An anchor may repeat only in mutually exclusive branches of one block
    // (IF … ELSE): a deliverable keeps one of them.
    let mut paths = std::collections::HashMap::new();
    branch_paths(&root, &mut Vec::new(), &mut paths);
    let path_of = |line: usize| paths.get(&(line - 1)).map(Vec::as_slice).unwrap_or_default();
    let mut seen: Vec<(String, usize)> = Vec::new();
    for (id, line) in anchor::anchors_with_lines(scan.text) {
        let clash = seen.iter().find(|(other, at)| *other == id && !exclusive(path_of(*at), path_of(line))).map(|(_, at)| *at);
        if let Some(at) = clash {
            diags.push(Diagnostic::new(
                "IMD-801",
                line,
                t!(
                    "kotwica „{{#{id}}}” powtórzona; pierwsza stoi w linii {at}",
                    "anchor “{{#{id}}}” is repeated; the first one is on line {at}"
                ),
            ));
        }
        seen.push((id, line));
    }

    // ---- leftovers of the provisional HTML markers ------------------------
    for range in scan.layout.comments() {
        let body = scan.text[range.clone()].trim_start().trim_start_matches("<!--").trim_start();
        let marker = ["@if", "@elif", "@else", "@end", "@row", "@table"].into_iter().find(|m| {
            body.strip_prefix(m).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric()))
        });
        if let Some(m) = marker {
            diags.push(Diagnostic::new(
                "IMD-701",
                scan.line_of(range.start),
                t!(
                    "znacznik prowizoryczny „<!-- {m} … -->” sprzed ITA-MD 1.0; przepisz go na dyrektywę (rozdział o migracji)",
                    "provisional marker “<!-- {m} … -->” from before ITA-MD 1.0; rewrite it as a directive (see the chapter on migration)"
                ),
            ));
        }
    }

    Analysis { block_roles, token_roles, tree: root, stats, diagnostics: diags }
}

/// For every source line (by index) in `nodes`: the branches it stands in,
/// from the outermost block in, as `(block's IF line, branch number)`; the
/// ELSE branch numbers after the IF and ELSE IF branches.
fn branch_paths(nodes: &[Node], path: &mut Vec<(usize, usize)>, out: &mut std::collections::HashMap<usize, Vec<(usize, usize)>>) {
    for node in nodes {
        match node {
            Node::Line(i) => {
                out.insert(*i, path.clone());
            }
            Node::Block(b) => {
                let branches = b.branches.iter().map(|(_, n)| n).chain(b.otherwise.as_ref().map(|(_, n)| n));
                for (k, children) in branches.enumerate() {
                    path.push((b.open, k));
                    branch_paths(children, path, out);
                    path.pop();
                }
            }
        }
    }
}

/// True if two lines with these branch paths never both reach a
/// deliverable: they stand in different branches of one block.
fn exclusive(a: &[(usize, usize)], b: &[(usize, usize)]) -> bool {
    for (x, y) in a.iter().zip(b) {
        if x.0 != y.0 {
            return false;
        }
        if x.1 != y.1 {
            return true;
        }
    }
    false
}

fn push_node(root: &mut Vec<Node>, stack: &mut [(usize, BlockNode)], node: Node) {
    match stack.last_mut() {
        Some((_, top)) => top.target().push(node),
        None => root.push(node),
    }
}

fn indent_warning(d: &Directive, indent: usize, top: &BlockNode) -> Diagnostic {
    let (raw, if_word, from, top_indent) = (&d.raw, d.other(Keyword::If), top.open + 1, top.indent);
    Diagnostic::new(
        "IMD-106",
        d.line,
        t!(
            "{raw} ma wcięcie {indent}, a ⟦{if_word}⟧ z linii {from} ma wcięcie {top_indent}; linie jednego bloku stoją w tym samym miejscu struktury dokumentu",
            "{raw} is indented by {indent}, but ⟦{if_word}⟧ on line {from} is indented by {top_indent}; the lines of one block stand at the same place of the document structure"
        ),
    )
}

/// TABLE needs levels in the settings, and must be followed (after blank
/// lines) by a table whose header names levels.
fn check_table_target(scan: &Scan, idx: usize, d: &Directive, settings: &Settings, diags: &mut Vec<Diagnostic>) {
    let no = idx + 1;
    let (table_word, columns) = (d.word(), lex::columns_option(d.lang));
    if !settings.has_levels() {
        diags.push(Diagnostic::new(
            "IMD-308",
            no,
            t!(
                "⟦{table_word}⟧ wymaga poziomów, a poziomy nie są zdefiniowane w itamd.json",
                "⟦{table_word}⟧ needs levels, but no levels are defined in itamd.json"
            ),
        ));
    }
    let next = (idx + 1..scan.lines.len()).find(|&j| !scan.lines[j].is_blank());
    let table = next.and_then(|j| {
        let l = &scan.lines[j];
        scan.layout.table_starting_in(l.start..l.start + l.text.len() + 1)
    });
    let Some(table) = table else {
        diags.push(Diagnostic::new(
            "IMD-304",
            no,
            t!(
                "po ⟦{table_word} · {columns}⟧ (i pustych liniach) musi zaczynać się tabela",
                "a table must start after ⟦{table_word} · {columns}⟧ (and blank lines)"
            ),
        ));
        return;
    };
    if !settings.has_levels() {
        return;
    }
    // The header row is the table's first line.
    let header_end = scan.text[table.start..].find('\n').map(|i| table.start + i).unwrap_or(table.end);
    if split_cells(&scan.text[table.start..header_end]).iter().all(|c| level_in(c, &settings.levels).is_none()) {
        let levels = settings.levels.join(", ");
        diags.push(Diagnostic::new(
            "IMD-307",
            no,
            t!(
                "nagłówek tabeli pod ⟦{table_word}⟧ nie zawiera nazw poziomów ({levels}); kompilator nie usunie żadnej kolumny",
                "the header of the table under ⟦{table_word}⟧ names no level ({levels}); the compiler removes no column"
            ),
        ));
    }
}

/// Cells of a GFM table line, as the reference generator splits them.
pub(crate) fn split_cells(line: &str) -> Vec<&str> {
    let mut s = line.trim();
    if let Some(r) = s.strip_prefix('|') {
        s = r;
    }
    if let Some(r) = s.strip_suffix('|') {
        s = r;
    }
    s.split('|').map(str::trim).collect()
}

/// The level a table header cell names: the first of `levels` that stands in
/// the cell as a separate word.
pub(crate) fn level_in<'a>(cell: &str, levels: &'a [String]) -> Option<&'a str> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    levels
        .iter()
        .map(String::as_str)
        .find(|level| {
            cell.match_indices(level).any(|(at, _)| {
                let before_ok = cell[..at].chars().next_back().is_none_or(|c| !word(c));
                let after_ok = cell[at + level.len()..].chars().next().is_none_or(|c| !word(c));
                before_ok && after_ok
            })
        })
}

/// Roles of a text line's tokens; returns (roles, inline groups, rows).
fn inline_roles(scan: &Scan, idx: usize, tokens: &[Token], diags: &mut Vec<Diagnostic>) -> (Vec<TokenRole>, usize, usize) {
    let no = idx + 1;
    let line = &scan.lines[idx];
    let cell = |t: &Token| scan.layout.cell_index(line.start + t.span().start);
    let mut roles = vec![TokenRole::Broken; tokens.len()];
    // Open groups: (token indices, else seen, cell of the opening token, broken).
    let mut stack: Vec<(Vec<usize>, bool, Option<usize>, bool)> = Vec::new();
    let mut finished: Vec<(Vec<usize>, bool)> = Vec::new();
    let mut rows = 0;
    for (ti, tok) in tokens.iter().enumerate() {
        let Token::Directive(d) = tok else { continue };
        let (raw, if_word) = (&d.raw, d.other(Keyword::If));
        match d.keyword {
            Keyword::Row => {
                rows += 1;
                if rows > 1 {
                    let row = d.word();
                    diags.push(Diagnostic::new(
                        "IMD-302",
                        no,
                        t!(
                            "w wierszu tabeli może stać tylko jedna dyrektywa ⟦{row}⟧",
                            "a table row may hold only one ⟦{row}⟧ directive"
                        ),
                    ));
                    continue;
                }
                if let Some(why) = row_misplacement(scan, idx, tok, d) {
                    diags.push(Diagnostic::new("IMD-301", no, format!("{raw}: {why}")));
                    continue;
                }
                roles[ti] = TokenRole::Row;
            }
            Keyword::Table => {
                let (table, columns) = (d.word(), lex::columns_option(d.lang));
                diags.push(Diagnostic::new(
                    "IMD-303",
                    no,
                    t!(
                        "{table} stoi w osobnej linii blokowej przed tabelą: „> 🔀 ⟦{table} · {columns}⟧”",
                        "{table} stands on a block line of its own before the table: “> 🔀 ⟦{table} · {columns}⟧”"
                    ),
                ));
            }
            Keyword::If => stack.push((vec![ti], false, cell(tok), false)),
            Keyword::ElseIf | Keyword::Else => {
                let Some(top) = stack.last_mut() else {
                    diags.push(Diagnostic::new(
                        "IMD-203",
                        no,
                        t!(
                            "{raw} w linii bez wcześniejszego ⟦{if_word}⟧ w tej linii",
                            "{raw} on a line without an earlier ⟦{if_word}⟧ on that line"
                        ),
                    ));
                    continue;
                };
                if top.1 {
                    let else_word = d.other(Keyword::Else);
                    diags.push(Diagnostic::new(
                        "IMD-204",
                        no,
                        t!(
                            "{raw} po ⟦{else_word}⟧; gałąź „w przeciwnym razie” jest ostatnia",
                            "{raw} after ⟦{else_word}⟧; the “else” branch is the last one"
                        ),
                    ));
                    top.3 = true;
                    continue;
                }
                if cell(tok) != top.2 {
                    diags.push(Diagnostic::new(
                        "IMD-205",
                        no,
                        t!(
                            "{raw} leży w innej komórce tabeli niż jego ⟦{if_word}⟧",
                            "{raw} lies in another table cell than its ⟦{if_word}⟧"
                        ),
                    ));
                    top.3 = true;
                }
                top.1 |= d.keyword == Keyword::Else;
                top.0.push(ti);
            }
            Keyword::End => {
                let end_word = d.word();
                let Some(mut top) = stack.pop() else {
                    diags.push(Diagnostic::new(
                        "IMD-202",
                        no,
                        t!(
                            "⟦{end_word}⟧ w linii bez wcześniejszego ⟦{if_word}⟧ w tej linii",
                            "⟦{end_word}⟧ on a line without an earlier ⟦{if_word}⟧ on that line"
                        ),
                    ));
                    continue;
                };
                if cell(tok) != top.2 {
                    diags.push(Diagnostic::new(
                        "IMD-205",
                        no,
                        t!(
                            "⟦{end_word}⟧ leży w innej komórce tabeli niż jego ⟦{if_word}⟧",
                            "⟦{end_word}⟧ lies in another table cell than its ⟦{if_word}⟧"
                        ),
                    ));
                    top.3 = true;
                }
                top.0.push(ti);
                finished.push((top.0, top.3));
            }
        }
    }
    for (members, ..) in &stack {
        let d = match &tokens[members[0]] {
            Token::Directive(d) => d,
            Token::Bad { .. } => unreachable!(),
        };
        let (raw, end_word) = (&d.raw, d.other(Keyword::End));
        diags.push(Diagnostic::new(
            "IMD-201",
            no,
            t!("{raw} bez ⟦{end_word}⟧ w tej samej linii", "{raw} without ⟦{end_word}⟧ on the same line"),
        ));
    }
    let groups = finished.len();
    for (members, broken) in finished {
        if broken {
            continue;
        }
        let last = members.len() - 1;
        for (k, &ti) in members.iter().enumerate() {
            roles[ti] = match k {
                0 => TokenRole::Open,
                _ if k == last => TokenRole::Close,
                _ => TokenRole::Branch,
            };
        }
    }
    (roles, groups, rows)
}

/// Why a row token is not at the start of a table row's first body cell
/// (`None` when it is).
fn row_misplacement(scan: &Scan, idx: usize, tok: &Token, d: &Directive) -> Option<String> {
    let line = &scan.lines[idx];
    let start = tok.span().start;
    let row = d.word();
    let Some(ci) = scan.layout.cell_index(line.start + start) else {
        return Some(t!("{row} stoi wyłącznie w wierszu tabeli GFM", "{row} stands only in a row of a GFM table"));
    };
    let cell = scan.layout.cell(ci);
    if cell.header {
        return Some(t!("{row} nie może stać w wierszu nagłówka tabeli", "{row} cannot stand in the header row of a table"));
    }
    if !cell.first {
        return Some(t!("{row} stoi w pierwszej komórce wiersza", "{row} stands in the first cell of the row"));
    }
    let prefix = line.text[..start].trim();
    if prefix != "|" {
        return Some(t!(
            "{row} stoi na samym początku pierwszej komórki, a wiersz zaczyna się od „|”",
            "{row} stands at the very start of the first cell, and the row starts with “|”"
        ));
    }
    None
}

/// The text of a line with its directives removed (as the reference
/// generator's `MARKER.sub("", line)`).
pub(crate) fn without_directives(scan: &Scan, idx: usize) -> String {
    let text = scan.lines[idx].text;
    let spans: Vec<std::ops::Range<usize>> = match &scan.kinds[idx] {
        LineKind::Block { directive, .. } => vec![directive.span.clone()],
        LineKind::Text { tokens } => tokens
            .iter()
            .filter_map(|t| match t {
                Token::Directive(d) => Some(d.span.clone()),
                Token::Bad { .. } => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let mut out = String::with_capacity(text.len());
    let mut pos = 0;
    for s in spans {
        out.push_str(&text[pos..s.start]);
        pos = s.end;
    }
    out.push_str(&text[pos..]);
    out
}

/// `^(#{1,6})\s+(.*)$`: heading level and text.
pub(crate) fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &line[level..];
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some((level, rest.trim_start()))
}

/// `^(\s*)(\d+[a-z]?\.|[a-z]\.|\d+\))\s+(.*)$`: indentation, designation,
/// and the rest of a numbered or lettered item.
pub(crate) fn item(line: &str) -> Option<(&str, &str, &str)> {
    let body = line.trim_start();
    let indent = &line[..line.len() - body.len()];
    let b = body.as_bytes();
    let digits = b.iter().take_while(|c| c.is_ascii_digit()).count();
    let des_len = if digits > 0 {
        match b.get(digits) {
            Some(b'.') => digits + 1,
            Some(b')') => digits + 1,
            Some(c) if c.is_ascii_lowercase() && b.get(digits + 1) == Some(&b'.') => digits + 2,
            _ => return None,
        }
    } else if b.first().is_some_and(u8::is_ascii_lowercase) && b.get(1) == Some(&b'.') {
        2
    } else {
        return None;
    };
    let rest = &body[des_len..];
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    Some((indent, &body[..des_len], rest.trim_start()))
}

/// The first non-blank line of a branch (descending into a leading nested
/// block's first branch), without directives.
pub(crate) fn head_line(scan: &Scan, nodes: &[Node]) -> String {
    for node in nodes {
        match node {
            Node::Block(b) => return head_line(scan, &b.branches[0].1),
            Node::Line(i) if !scan.lines[*i].is_blank() => return without_directives(scan, *i),
            Node::Line(_) => {}
        }
    }
    String::new()
}

fn check_units(scan: &Scan, nodes: &[Node], diags: &mut Vec<Diagnostic>) {
    for node in nodes {
        let Node::Block(b) = node else { continue };
        let all = b.branches.iter().chain(b.otherwise.as_ref());
        for (_, children) in all.clone() {
            check_units(scan, children, diags);
        }
        // An unclosed block is already an error; its extent is meaningless.
        if b.stub == Stub::None || b.close.is_none() {
            continue;
        }
        let head = head_line(scan, &b.branches[0].1);
        if heading(&head).is_some() {
            continue;
        }
        let no = b.open + 1;
        if item(&head).is_none() {
            let shown: String = head.chars().take(60).collect();
            let stub = b.stub.word_in(b.lang);
            let none = format!("{}: {}", lex::stub_option(b.lang), Stub::None.word_in(b.lang));
            diags.push(Diagnostic::new(
                "IMD-602",
                no,
                t!(
                    "pierwsza linia bloku („{shown}”) nie jest nagłówkiem ani punktem numerowanym, więc zaślepka „{stub}” nie ma oznaczenia; użyj „{none}” albo zacznij blok od jednostki",
                    "the first line of the block (“{shown}”) is neither a heading nor a numbered item, so the stub “{stub}” has no designation; use “{none}” or start the block with a unit"
                ),
            ));
        }
        for (line, children) in all {
            let units = children
                .iter()
                .filter(|c| match c {
                    Node::Line(i) => {
                        let t = scan.lines[*i].text;
                        heading(t).is_some() || item(t).is_some_and(|(ind, ..)| ind.len() == b.indent)
                    }
                    Node::Block(_) => false,
                })
                .count();
            if units > 1 {
                diags.push(Diagnostic::new(
                    "IMD-601",
                    line + 1,
                    t!(
                        "gałąź obejmuje {units} jednostki na poziomie bloku; zaślepka zastąpiłaby je jednym oznaczeniem i numeracja by zniknęła — podziel blok na jednostki",
                        "the branch covers {units} units at the block's level; a stub would replace them with one designation and the numbering would disappear — split the block into units"
                    ),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::lex::scan;
    use super::*;
    use crate::i18n::with_lang;

    fn levels() -> Settings {
        Settings::parse(r#"{"levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}}"#).unwrap()
    }

    fn codes_with(text: &str, settings: Option<&Settings>) -> Vec<&'static str> {
        let s = scan(text);
        let a = analyze(&s, None, settings);
        let mut c: Vec<&str> = s.diagnostics.iter().chain(&a.diagnostics).map(|d| d.code).collect();
        c.sort();
        c
    }

    fn codes(text: &str) -> Vec<&'static str> {
        codes_with(text, None)
    }

    #[test]
    fn test_heading_and_item_matchers() {
        assert_eq!(heading("## S10. Express service"), Some((2, "S10. Express service")));
        assert_eq!(heading("###   § 1a. X"), Some((3, "§ 1a. X")));
        assert_eq!(heading("####### x"), None);
        assert_eq!(heading("#x"), None);
        assert_eq!(heading(" ## x"), None);
        assert_eq!(item("6. **Title.** text"), Some(("", "6.", "**Title.** text")));
        assert_eq!(item("   a. text"), Some(("   ", "a.", "text")));
        assert_eq!(item("1a. text"), Some(("", "1a.", "text")));
        assert_eq!(item("1) text"), Some(("", "1)", "text")));
        assert_eq!(item("12. x"), Some(("", "12.", "x")));
        assert_eq!(item("A. x"), None);
        assert_eq!(item("6.x"), None);
        assert_eq!(item("ab. x"), None);
        assert_eq!(item("- x"), None);
    }

    #[test]
    fn test_level_in_header_cells() {
        let s = levels();
        assert_eq!(level_in("**Basic plan**", &s.levels), Some("Basic"));
        assert_eq!(level_in("Premium", &s.levels), Some("Premium"));
        assert_eq!(level_in("PremiumPlus", &s.levels), None);
        assert_eq!(level_in("XStandard", &s.levels), None);
        assert_eq!(level_in("Feature", &s.levels), None);
        assert_eq!(level_in("Basic", &[]), None);
        assert_eq!(split_cells("| a | b |"), ["a", "b"]);
        assert_eq!(split_cells("a | b"), ["a", "b"]);
    }

    #[test]
    fn test_well_formed_blocks_and_tree() {
        let text = "> 🔀 ⟦JEŻELI a⟧\n\n1. x\n> 🔀 ⟦ALBO JEŻELI b⟧\n\n1. y\n> 🔀 ⟦W PRZECIWNYM RAZIE⟧\n\n1. z\n> 🔀 ⟦KONIEC⟧\n\ntail\n";
        let s = scan(text);
        let a = analyze(&s, None, None);
        assert!(s.diagnostics.is_empty() && a.diagnostics.is_empty(), "{:?}", a.diagnostics);
        assert_eq!(a.block_roles[0], Some(BlockRole::Open(0)));
        assert_eq!(a.block_roles[3], Some(BlockRole::Branch(0)));
        assert_eq!(a.block_roles[6], Some(BlockRole::Branch(0)));
        assert_eq!(a.block_roles[9], Some(BlockRole::Close(0)));
        assert_eq!(a.stats.blocks, 1);
        let Node::Block(b) = &a.tree[0] else { panic!() };
        assert_eq!(b.branches.len(), 2);
        assert!(b.otherwise.is_some());
        // The blank line after each directive line is consumed, as in the reference.
        assert!(matches!(b.branches[0].1[..], [Node::Line(2)]));
        assert!(matches!(a.tree[1..], [Node::Line(11)]));
        // The same block in English keywords, and mixed: the same tree.
        for other in [
            text.replace("JEŻELI a", "IF a").replace("ALBO JEŻELI", "ELSE IF").replace("W PRZECIWNYM RAZIE", "ELSE").replace("KONIEC", "END"),
            text.replace("ALBO JEŻELI", "ELSE IF").replace("KONIEC", "END"),
        ] {
            let s = scan(&other);
            let a2 = analyze(&s, None, None);
            assert!(s.diagnostics.is_empty() && a2.diagnostics.is_empty(), "{:?}", a2.diagnostics);
            assert_eq!(a2.block_roles, a.block_roles);
        }
    }

    #[test]
    fn test_block_structure_errors() {
        assert_eq!(codes("> 🔀 ⟦JEŻELI a⟧\n\ntext\n"), ["IMD-101"]);
        assert_eq!(codes("text\n> 🔀 ⟦KONIEC⟧\n"), ["IMD-102"]);
        assert_eq!(codes("> 🔀 ⟦ALBO JEŻELI a⟧\n"), ["IMD-103"]);
        assert_eq!(codes("> 🔀 ⟦ELSE⟧\n"), ["IMD-103"]);
        assert_eq!(
            codes("> 🔀 ⟦JEŻELI a⟧\n\n1. x\n> 🔀 ⟦W PRZECIWNYM RAZIE⟧\n\n1. y\n> 🔀 ⟦ALBO JEŻELI b⟧\n\ntext\n> 🔀 ⟦KONIEC⟧\n"),
            ["IMD-104"]
        );
        assert_eq!(codes("> 🔀 ⟦JEŻELI a⟧\n1. x\n> 🔀 ⟦KONIEC⟧\n"), ["IMD-105"]);
        assert_eq!(codes("> 🔀 ⟦IF a⟧\n\n1. x\n   > 🔀 ⟦END⟧\n"), ["IMD-106"]);
        // Directive lines inside code never count.
        assert!(codes("```\n> 🔀 ⟦KONIEC⟧\n```\n").is_empty());
    }

    #[test]
    fn test_structure_messages_in_both_languages() {
        let msg = |text: &str| {
            let s = scan(text);
            analyze(&s, None, None).diagnostics.into_iter().map(|d| d.message).collect::<Vec<_>>()
        };
        with_lang(Lang::Pl, || {
            assert_eq!(msg("> 🔀 ⟦JEŻELI a⟧\n\ntext\n"), ["⟦JEŻELI⟧ bez ⟦KONIEC⟧: blok nie jest zamknięty do końca pliku"]);
            assert_eq!(msg("text\n> 🔀 ⟦KONIEC⟧\n"), ["⟦KONIEC⟧ bez otwartego ⟦JEŻELI⟧ w linii blokowej"]);
            assert_eq!(msg("a ⟦KONIEC⟧ b\n"), ["⟦KONIEC⟧ w linii bez wcześniejszego ⟦JEŻELI⟧ w tej linii"]);
        });
        with_lang(Lang::En, || {
            assert_eq!(msg("> 🔀 ⟦IF a⟧\n\ntext\n"), ["⟦IF⟧ without ⟦END⟧: the block is not closed before the end of the file"]);
            assert_eq!(msg("text\n> 🔀 ⟦END⟧\n"), ["⟦END⟧ without an open ⟦IF⟧ on a block line"]);
            assert_eq!(msg("a ⟦END⟧ b\n"), ["⟦END⟧ on a line without an earlier ⟦IF⟧ on that line"]);
        });
    }

    #[test]
    fn test_inline_groups() {
        let text = "a ⟦JEŻELI x⟧b⟦ALBO JEŻELI y⟧c⟦W PRZECIWNYM RAZIE⟧d⟦KONIEC⟧ e (⟦IF z⟧f⟦END⟧)\n";
        let s = scan(text);
        let a = analyze(&s, None, None);
        assert!(a.diagnostics.is_empty());
        use TokenRole::*;
        assert_eq!(a.token_roles[0], [Open, Branch, Branch, Close, Open, Close]);
        assert_eq!(a.stats.inline, 2);
        // Nested groups, mixed languages.
        let s = scan("⟦JEŻELI a⟧x (⟦IF b⟧y⟦ELSE⟧z⟦KONIEC⟧)⟦END⟧\n");
        let a = analyze(&s, None, None);
        assert!(a.diagnostics.is_empty());
        assert_eq!(a.token_roles[0], [Open, Open, Branch, Close, Close]);
    }

    #[test]
    fn test_inline_errors() {
        assert_eq!(codes("a ⟦JEŻELI x⟧ b\n"), ["IMD-201"]);
        assert_eq!(codes("a ⟦KONIEC⟧ b\n"), ["IMD-202"]);
        assert_eq!(codes("a ⟦KONIEC⟧⟦JEŻELI x⟧ b\n"), ["IMD-201", "IMD-202"]);
        assert_eq!(codes("a ⟦W PRZECIWNYM RAZIE⟧ b\n"), ["IMD-203"]);
        assert_eq!(codes("⟦IF x⟧a⟦ELSE⟧b⟦ELSE IF y⟧c⟦END⟧\n"), ["IMD-204"]);
        assert_eq!(codes("| ⟦JEŻELI x⟧a | b⟦KONIEC⟧ |\n|---|---|\n| c | d |\n"), ["IMD-205"]);
        assert_eq!(codes("| h | h2 |\n|---|---|\n| ⟦JEŻELI x⟧a | b⟦KONIEC⟧ |\n"), ["IMD-205"]);
        assert!(codes("| h | h2 |\n|---|---|\n| ⟦JEŻELI x⟧a⟦KONIEC⟧ | b |\n").is_empty());
    }

    #[test]
    fn test_row_and_table_placement() {
        let ok = "| Item | Basic | Premium |\n|---|---|---|\n| ⟦WIERSZ plan == Basic⟧**Setup** | x | y |\n";
        assert!(codes(ok).is_empty());
        assert_eq!(codes("⟦WIERSZ a⟧ text\n"), ["IMD-301"]);
        assert_eq!(codes("| ⟦ROW a⟧h | h2 |\n|---|---|\n| c | d |\n"), ["IMD-301"]);
        assert_eq!(codes("| h | h2 |\n|---|---|\n| c | ⟦WIERSZ a⟧d |\n"), ["IMD-301"]);
        assert_eq!(codes("| h | h2 |\n|---|---|\n| c ⟦WIERSZ a⟧ | d |\n"), ["IMD-301"]);
        assert_eq!(codes("| h | h2 |\n|---|---|\n| ⟦WIERSZ a⟧⟦ROW b⟧c | d |\n"), ["IMD-302"]);
        assert_eq!(codes("a ⟦TABELA · kolumny: poziom⟧ b\n"), ["IMD-303"]);
        let s = levels();
        let table = "> 🔀 ⟦TABELA · kolumny: poziom⟧\n\n| Feature | Basic | Premium |\n|---|---|---|\n| x | 1 | 2 |\n";
        assert!(codes_with(table, Some(&s)).is_empty());
        assert!(codes_with(&table.replace("TABELA · kolumny: poziom", "TABLE · columns: level"), Some(&s)).is_empty());
        assert_eq!(codes_with("> 🔀 ⟦TABELA · kolumny: poziom⟧\n\ntext\n", Some(&s)), ["IMD-304"]);
        assert_eq!(codes_with("> 🔀 ⟦TABLE · columns: level⟧\n\n| a | b |\n|---|---|\n| 1 | 2 |\n", Some(&s)), ["IMD-307"]);
        // Without levels in the settings a level table cannot be compiled.
        assert_eq!(codes(table), ["IMD-308"]);
        with_lang(Lang::En, || {
            let sc = scan("> 🔀 ⟦TABLE · columns: level⟧\n\n| a | Basic |\n|---|---|\n| 1 | 2 |\n");
            let a = analyze(&sc, None, None);
            assert_eq!(a.diagnostics[0].message, "⟦TABLE⟧ needs levels, but no levels are defined in itamd.json");
        });
    }

    #[test]
    fn test_units_of_stubbed_blocks() {
        // One item: fine. Heading head: any number of items.
        assert!(codes("> 🔀 ⟦JEŻELI a⟧\n\n6. **X.** text\n> 🔀 ⟦KONIEC⟧\n").is_empty());
        assert!(codes("> 🔀 ⟦IF a⟧\n\n## S5. X\n\n1. a\n2. b\n> 🔀 ⟦END⟧\n").is_empty());
        assert_eq!(codes("> 🔀 ⟦JEŻELI a⟧\n\n6. x\n7. y\n> 🔀 ⟦KONIEC⟧\n"), ["IMD-601"]);
        assert_eq!(codes("> 🔀 ⟦JEŻELI a⟧\n\nA plain paragraph.\n> 🔀 ⟦KONIEC⟧\n"), ["IMD-602"]);
        // `stub: none` needs no designation.
        assert!(codes("> 🔀 ⟦JEŻELI a · zaślepka: brak⟧\n\nA plain paragraph.\n> 🔀 ⟦KONIEC⟧\n").is_empty());
        assert!(codes("> 🔀 ⟦IF a · stub: none⟧\n\nA plain paragraph.\n> 🔀 ⟦END⟧\n").is_empty());
        // Items deeper than the block do not count as units of the block.
        assert!(codes("> 🔀 ⟦JEŻELI a⟧\n\n6. x\n\n   a. sub\n\n   b. sub\n> 🔀 ⟦KONIEC⟧\n").is_empty());
        with_lang(Lang::En, || {
            let s = scan("> 🔀 ⟦IF a⟧\n\nA plain paragraph.\n> 🔀 ⟦END⟧\n");
            assert_eq!(
                analyze(&s, None, None).diagnostics[0].message,
                "the first line of the block (“A plain paragraph.”) is neither a heading nor a numbered item, so the stub “number” has no designation; use “stub: none” or start the block with a unit"
            );
        });
    }

    #[test]
    fn test_repeated_anchors() {
        assert!(codes("## {#intro} Intro\n\n1. {#express} Express.\n").is_empty());
        assert_eq!(codes("## {#intro} Intro\n\n1. {#intro} Again.\n"), ["IMD-801"]);
        // In code an anchor is only text.
        assert!(codes("{#a} x\n\n```\n{#a} y\n```\n").is_empty());
        // Mutually exclusive branches of one block may share an anchor …
        let branches = "> 🔀 ⟦IF express⟧\n\n4. {#delivery} Next day.\n> 🔀 ⟦ELSE IF pickup⟧\n\n4. {#delivery} At the shop.\n> 🔀 ⟦ELSE⟧\n\n4. {#delivery} In five days.\n> 🔀 ⟦END⟧\n";
        assert!(codes(branches).is_empty(), "{:?}", codes(branches));
        // … also when the anchors stand in blocks nested in those branches …
        let nested = "> 🔀 ⟦IF express⟧\n\n> 🔀 ⟦IF weekend⟧\n\n4. {#delivery} Saturday.\n> 🔀 ⟦END⟧\n\n> 🔀 ⟦ELSE⟧\n\n4. {#delivery} Monday.\n> 🔀 ⟦END⟧\n";
        assert!(codes(nested).is_empty(), "{:?}", codes(nested));
        // … but not outside the block, nor in two separate blocks.
        assert_eq!(codes(&format!("{branches}\n{{#delivery}} Again.\n")), ["IMD-801"]);
        let separate = "> 🔀 ⟦IF express⟧\n\n4. {#delivery} Next day.\n> 🔀 ⟦END⟧\n\n> 🔀 ⟦IF pickup⟧\n\n4. {#delivery} Later.\n> 🔀 ⟦END⟧\n";
        assert_eq!(codes(separate), ["IMD-801"]);
        with_lang(Lang::Pl, || {
            let s = scan("{#a} x\n\n{#a} y\n");
            assert_eq!(analyze(&s, None, None).diagnostics[0].message, "kotwica „{#a}” powtórzona; pierwsza stoi w linii 1");
            assert_eq!(analyze(&s, None, None).diagnostics[0].line, 3);
        });
    }

    #[test]
    fn test_provisional_markers() {
        assert_eq!(codes("<!-- @if plan >= Standard -->\n\ntext\n\n<!-- @end -->\n"), ["IMD-701", "IMD-701"]);
        assert_eq!(codes("a <!-- @row express --> b\n"), ["IMD-701"]);
        assert!(codes("<!-- @ifx -->\n<!-- an ordinary comment -->\n").is_empty());
        assert!(codes("```\n<!-- @if a -->\n```\n").is_empty());
    }
}
