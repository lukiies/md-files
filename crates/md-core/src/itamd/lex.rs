//! Lexing: find the ITA-MD directives of a source and read each one.
//!
//! Every line is one of: code (never touched), a block directive line
//! (`<indent>> 🔀 ⟦…⟧`), a broken 🔀 line, or a text line that may carry
//! inline and row directives. Problems are reported with catalogue codes as
//! they are found; later passes (structure, expressions) add their own.
//!
//! Every keyword and option has a Polish and an English spelling (one table,
//! [`TERMS`]); both mean the same, also mixed in one document. A directive's
//! language is the language of its keyword.

use std::ops::Range;

use super::diag::Diagnostic;
use super::expr::{self, Expr};
use crate::i18n::{self, Lang};
use crate::source::{self, Layout, SourceLine};
use crate::t;

/// U+1F500, the emoji that turns a working note into a block directive.
pub const DIRECTIVE_EMOJI: char = '\u{1F500}';
const OPEN: char = '⟦';
const CLOSE: char = '⟧';

/// A word of the directive syntax.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Term {
    If,
    ElseIf,
    Else,
    End,
    Row,
    Table,
    StubOption,
    ColumnsOption,
    Number,
    Title,
    NoStub,
    Level,
}

/// The one table of equivalent words of the directive syntax: Polish,
/// English.
const TERMS: [(Term, &str, &str); 12] = [
    (Term::If, "JEŻELI", "IF"),
    (Term::ElseIf, "ALBO JEŻELI", "ELSE IF"),
    (Term::Else, "W PRZECIWNYM RAZIE", "ELSE"),
    (Term::End, "KONIEC", "END"),
    (Term::Row, "WIERSZ", "ROW"),
    (Term::Table, "TABELA", "TABLE"),
    (Term::StubOption, "zaślepka", "stub"),
    (Term::ColumnsOption, "kolumny", "columns"),
    (Term::Number, "numer", "number"),
    (Term::Title, "tytuł", "title"),
    (Term::NoStub, "brak", "none"),
    (Term::Level, "poziom", "level"),
];

/// The spelling of `term` in `lang`.
fn spell(term: Term, lang: Lang) -> &'static str {
    let (_, pl, en) = TERMS.iter().find(|(t, ..)| *t == term).expect("every term is in TERMS");
    match lang {
        Lang::Pl => pl,
        Lang::En => en,
    }
}

/// The term among `among` spelled `word` (in either language), with the
/// language of the spelling.
fn lookup(word: &str, among: &[Term]) -> Option<(Term, Lang)> {
    TERMS.iter().filter(|(t, ..)| among.contains(t)).find_map(|(t, pl, en)| {
        if *pl == word {
            Some((*t, Lang::Pl))
        } else if *en == word {
            Some((*t, Lang::En))
        } else {
            None
        }
    })
}

/// A directive keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    /// `JEŻELI` / `IF`
    If,
    /// `ALBO JEŻELI` / `ELSE IF`
    ElseIf,
    /// `W PRZECIWNYM RAZIE` / `ELSE`
    Else,
    /// `KONIEC` / `END`
    End,
    /// `WIERSZ` / `ROW`
    Row,
    /// `TABELA` / `TABLE`
    Table,
}

impl Keyword {
    /// In the order a reader tries them: a longer keyword before the one it
    /// starts with (`ALBO JEŻELI` before `JEŻELI`, `ELSE IF` before `ELSE`).
    const ALL: [Keyword; 6] =
        [Keyword::ElseIf, Keyword::Else, Keyword::If, Keyword::End, Keyword::Row, Keyword::Table];

    fn term(self) -> Term {
        match self {
            Keyword::If => Term::If,
            Keyword::ElseIf => Term::ElseIf,
            Keyword::Else => Term::Else,
            Keyword::End => Term::End,
            Keyword::Row => Term::Row,
            Keyword::Table => Term::Table,
        }
    }

    /// The keyword in the user-interface language.
    pub fn word(self) -> &'static str {
        self.word_in(i18n::lang())
    }

    /// The keyword as written in `lang`.
    pub fn word_in(self, lang: Lang) -> &'static str {
        spell(self.term(), lang)
    }

    fn takes_expression(self) -> bool {
        matches!(self, Keyword::If | Keyword::ElseIf | Keyword::Row)
    }
}

/// What a compiler leaves when a block or row does not apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stub {
    /// `numer` / `number`: the unit's designation and the stub sentence.
    Number,
    /// `tytuł` / `title`: the designation with its title and the stub
    /// sentence.
    Title,
    /// `brak` / `none`: nothing.
    None,
}

impl Stub {
    fn term(self) -> Term {
        match self {
            Stub::Number => Term::Number,
            Stub::Title => Term::Title,
            Stub::None => Term::NoStub,
        }
    }

    /// The option value in the user-interface language.
    pub fn word(self) -> &'static str {
        self.word_in(i18n::lang())
    }

    /// The option value as written in `lang`.
    pub fn word_in(self, lang: Lang) -> &'static str {
        spell(self.term(), lang)
    }
}

/// The option name `zaślepka` / `stub` in `lang`.
pub(crate) fn stub_option(lang: Lang) -> &'static str {
    spell(Term::StubOption, lang)
}

/// `kolumny: poziom` / `columns: level` in `lang`.
pub(crate) fn columns_option(lang: Lang) -> String {
    format!("{}: {}", spell(Term::ColumnsOption, lang), spell(Term::Level, lang))
}

/// One directive as read from the source.
#[derive(Debug, Clone)]
pub struct Directive {
    pub keyword: Keyword,
    /// The language of the keyword as written.
    pub lang: Lang,
    /// The expression as written (trimmed); empty when absent.
    pub expr_text: String,
    /// The parsed expression, when present and well-formed.
    pub expr: Option<Expr>,
    /// `zaślepka: …` / `stub: …`, when given.
    pub stub: Option<Stub>,
    /// The directive exactly as written, brackets included.
    pub raw: String,
    /// 1-based source line.
    pub line: usize,
    /// Byte range of the directive within its line.
    pub span: Range<usize>,
}

impl Directive {
    /// The directive's keyword as written (in its own language).
    pub fn word(&self) -> &'static str {
        self.keyword.word_in(self.lang)
    }

    /// Another keyword, in this directive's language.
    pub(crate) fn other(&self, keyword: Keyword) -> &'static str {
        keyword.word_in(self.lang)
    }
}

/// A bracketed piece of a text line.
#[derive(Debug, Clone)]
pub(crate) enum Token {
    Directive(Directive),
    /// Something that is not a directive: a stray bracket or an unknown
    /// keyword. Kept so viewers can mark it.
    Bad { span: Range<usize> },
}

impl Token {
    pub fn span(&self) -> &Range<usize> {
        match self {
            Token::Directive(d) => &d.span,
            Token::Bad { span, .. } => span,
        }
    }
}

/// What a source line is.
#[derive(Debug, Clone)]
pub(crate) enum LineKind {
    /// Inside a code block or a block-level HTML comment.
    Code,
    /// A block directive line. `recovered` lines broke a lexical rule of the
    /// line shape (reported as IMD-004) but hold a readable directive.
    Block { indent: usize, directive: Directive, recovered: bool },
    /// A 🔀 line without a usable directive (reported).
    BadBlock,
    /// Any other line, with its bracketed pieces in order.
    Text { tokens: Vec<Token> },
}

/// A lexed source.
pub(crate) struct Scan<'a> {
    pub text: &'a str,
    pub lines: Vec<SourceLine<'a>>,
    pub kinds: Vec<LineKind>,
    pub layout: Layout,
    pub diagnostics: Vec<Diagnostic>,
}

impl Scan<'_> {
    /// 1-based line number of byte `pos`.
    pub fn line_of(&self, pos: usize) -> usize {
        self.lines.partition_point(|l| l.start <= pos).max(1)
    }
}

/// Lex `text` (which must not start with a BOM).
pub(crate) fn scan(text: &str) -> Scan<'_> {
    let layout = Layout::of(text);
    let lines = source::lines(text);
    let mut diagnostics = Vec::new();
    let mut kinds = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        kinds.push(classify(line, idx + 1, &layout, &mut diagnostics));
    }
    Scan { text, lines, kinds, layout, diagnostics }
}

fn classify(line: &SourceLine, no: usize, layout: &Layout, diags: &mut Vec<Diagnostic>) -> LineKind {
    let t = line.text;
    let lead = t.len() - t.trim_start().len();
    let body = &t[lead..];
    if !body.is_empty() && layout.is_block_excluded(line.start + lead) {
        return LineKind::Code;
    }
    if let Some(after) = body.strip_prefix('>') {
        if after.trim_start().starts_with(DIRECTIVE_EMOJI) {
            return block_line(t, lead, after, no, diags);
        }
    }
    LineKind::Text { tokens: text_tokens(line, no, layout, diags) }
}

/// Read a line whose blockquote content starts with 🔀.
fn block_line(t: &str, lead: usize, after: &str, no: usize, diags: &mut Vec<Diagnostic>) -> LineKind {
    let mut shape: Vec<String> = Vec::new();
    if t[..lead].chars().any(|c| c != ' ') {
        shape.push(t!(
            "wcięcie linii dyrektywy składa się wyłącznie ze spacji",
            "the indentation of a directive line consists of spaces only"
        ));
    }
    if !after.starts_with(' ') || after[1..].starts_with(char::is_whitespace) {
        shape.push(t!("po „>” stoi dokładnie jedna spacja", "exactly one space follows “>”"));
    }
    let mut rest = &after.trim_start()[DIRECTIVE_EMOJI.len_utf8()..];
    if let Some(r) = rest.strip_prefix('\u{FE0F}') {
        shape.push(t!(
            "po 🔀 nie może stać selektor wariantu U+FE0F (emoji bez dodatków)",
            "🔀 must not be followed by the variation selector U+FE0F (the bare emoji)"
        ));
        rest = r;
    }
    let Some(open) = rest.find(OPEN) else {
        diags.push(Diagnostic::new(
            "IMD-004",
            no,
            t!(
                "linia „> 🔀” bez dyrektywy; emoji 🔀 jest zastrzeżone dla dyrektyw ITA-MD",
                "a “> 🔀” line without a directive; the 🔀 emoji is reserved for ITA-MD directives"
            ),
        ));
        return LineKind::BadBlock;
    };
    if !rest[..open].trim().is_empty() {
        diags.push(Diagnostic::new(
            "IMD-004",
            no,
            t!("między 🔀 a „⟦” nie może być tekstu", "no text may stand between 🔀 and “⟦”"),
        ));
        return LineKind::BadBlock;
    }
    if &rest[..open] != " " {
        shape.push(t!("między 🔀 a „⟦” stoi dokładnie jedna spacja", "exactly one space stands between 🔀 and “⟦”"));
    }
    let Some(close_rel) = rest[open..].find(CLOSE) else {
        diags.push(Diagnostic::new(
            "IMD-001",
            no,
            t!("dyrektywa blokowa nie ma nawiasu zamykającego „⟧”", "the block directive has no closing bracket “⟧”"),
        ));
        return LineKind::BadBlock;
    };
    let close = open + close_rel + CLOSE.len_utf8();
    let tail = &rest[close..];
    // Byte offset of `rest` within the line.
    let base = t.len() - rest.len();
    let span = base + open..base + close;
    let directive = read(&rest[open..close], no, span, true, diags);
    if !tail.trim().is_empty() {
        let what = if tail.contains(OPEN) {
            t!("w linii blokowej stoi dokładnie jedna dyrektywa", "a block line holds exactly one directive")
        } else {
            t!("po dyrektywie w linii blokowej nie może być tekstu", "no text may follow the directive on a block line")
        };
        diags.push(Diagnostic::new("IMD-004", no, what));
        return LineKind::BadBlock;
    }
    let Some(directive) = directive else {
        return LineKind::BadBlock;
    };
    if directive.keyword == Keyword::Row {
        let row = directive.word();
        diags.push(Diagnostic::new(
            "IMD-306",
            no,
            t!(
                "{row} stoi na początku pierwszej komórki wiersza tabeli, nie w osobnej linii (linia cytatu przerwałaby tabelę)",
                "{row} stands at the start of the first cell of a table row, not on a line of its own (a quote line would break the table)"
            ),
        ));
        return LineKind::BadBlock;
    }
    for why in shape.iter() {
        diags.push(Diagnostic::new("IMD-004", no, why.clone()));
    }
    LineKind::Block { indent: lead, directive, recovered: !shape.is_empty() }
}

/// Find the bracketed pieces of an ordinary line.
fn text_tokens(line: &SourceLine, no: usize, layout: &Layout, diags: &mut Vec<Diagnostic>) -> Vec<Token> {
    let t = line.text;
    let mut tokens = Vec::new();
    let mut open: Option<usize> = None;
    for (i, c) in t.char_indices() {
        if (c != OPEN && c != CLOSE) || layout.is_excluded(line.start + i) {
            continue;
        }
        if c == OPEN {
            if let Some(o) = open {
                let column = col(t, o);
                diags.push(Diagnostic::new(
                    "IMD-001",
                    no,
                    t!(
                        "„⟦” w kolumnie {column} nie ma pary „⟧” przed następnym „⟦”",
                        "“⟦” in column {column} has no matching “⟧” before the next “⟦”"
                    ),
                ));
                tokens.push(Token::Bad { span: o..i });
            }
            open = Some(i);
        } else {
            let end = i + CLOSE.len_utf8();
            match open.take() {
                Some(o) => match read(&t[o..end], no, o..end, false, diags) {
                    Some(d) => tokens.push(Token::Directive(d)),
                    None => tokens.push(Token::Bad { span: o..end }),
                },
                None => {
                    let column = col(t, i);
                    diags.push(Diagnostic::new(
                        "IMD-003",
                        no,
                        t!("„⟧” w kolumnie {column} bez „⟦”", "“⟧” in column {column} without “⟦”"),
                    ));
                    tokens.push(Token::Bad { span: i..end });
                }
            }
        }
    }
    if let Some(o) = open {
        let column = col(t, o);
        diags.push(Diagnostic::new(
            "IMD-001",
            no,
            t!(
                "„⟦” w kolumnie {column} nie ma pary „⟧” w tej linii",
                "“⟦” in column {column} has no matching “⟧” on this line"
            ),
        ));
        tokens.push(Token::Bad { span: o..t.len() });
    }
    tokens
}

/// 1-based character column of byte `i` in `t`.
fn col(t: &str, i: usize) -> usize {
    t[..i].chars().count() + 1
}

/// Hint for a word that is almost a keyword.
fn keyword_hint(inner: &str) -> String {
    let first: String = inner.chars().take_while(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    let capitals = i18n::pick(" słowa kluczowe pisze się wielkimi literami", " keywords are written in capital letters");
    let (word, note) = match first.as_str() {
        "JEŻELI" | "JEZELI" | "JEŚLI" | "JESLI" => {
            return t!(" (czy chodziło o „JEŻELI”? słowa kluczowe pisze się wielkimi literami, z polskimi znakami)", " (did you mean “JEŻELI”? keywords are written in capital letters, with Polish characters)")
        }
        "ALBO" => ("ALBO JEŻELI", ""),
        "W" | "INACZEJ" => ("W PRZECIWNYM RAZIE", ""),
        "KONIEC" => ("KONIEC", capitals),
        "WIERSZ" => ("WIERSZ", ""),
        "TABELA" => ("TABELA", ""),
        "IF" => ("IF", capitals),
        "ELIF" | "ELSEIF" => ("ELSE IF", ""),
        "ELSE" => ("ELSE", capitals),
        "END" | "ENDIF" => ("END", capitals),
        "ROW" => ("ROW", capitals),
        "TABLE" => ("TABLE", capitals),
        _ => return String::new(),
    };
    let note = if note.is_empty() { String::new() } else { format!("?{note}") };
    let close = if note.is_empty() { "?" } else { "" };
    t!(" (czy chodziło o „{word}”{note}{close})", " (did you mean “{word}”{note}{close})")
}

/// Every keyword spelled in `lang`, comma-separated.
fn keyword_list(lang: Lang) -> String {
    [Keyword::If, Keyword::ElseIf, Keyword::Else, Keyword::End, Keyword::Row, Keyword::Table]
        .iter()
        .map(|k| k.word_in(lang))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Read one directive (`raw` includes both brackets). Returns `None` when
/// the bracket does not start with a keyword (IMD-002).
pub(crate) fn read(raw: &str, no: usize, span: Range<usize>, block: bool, diags: &mut Vec<Diagnostic>) -> Option<Directive> {
    let inner = &raw[OPEN.len_utf8()..raw.len() - CLOSE.len_utf8()];
    let found = Keyword::ALL.into_iter().find_map(|k| {
        [Lang::Pl, Lang::En].into_iter().find_map(|lang| {
            inner
                .strip_prefix(k.word_in(lang))
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
                .then_some((k, lang))
        })
    });
    let Some((keyword, lang)) = found else {
        let shown: String = inner.chars().take(24).collect();
        let (pl, en) = (keyword_list(Lang::Pl), keyword_list(Lang::En));
        let hint = keyword_hint(inner);
        diags.push(Diagnostic::new(
            "IMD-002",
            no,
            t!(
                "„⟦{shown}…”: po „⟦” musi stać słowo kluczowe ({pl} albo {en}){hint}",
                "“⟦{shown}…”: “⟦” must be followed by a keyword ({en} or {pl}){hint}"
            ),
        ));
        return None;
    };
    let word = keyword.word_in(lang);
    let before = diags.len();
    let rest = &inner[word.len()..];
    let arg = rest.trim();
    let mut parts = arg.split('·');
    let expr_text = parts.next().unwrap_or("").trim().to_string();
    let mut stub = None;
    let mut level_columns = false;
    // Options in canonical spelling: in the keyword's language.
    let mut canonical_opts: Vec<String> = Vec::new();
    let mut seen: Vec<Term> = Vec::new();
    let place = if block { i18n::pick(" (blok)", " (block)") } else { i18n::pick(" (w linii)", " (inline)") };
    for part in parts {
        let p = part.trim();
        let Some((name, value)) = p.split_once(':') else {
            let msg = if p.is_empty() {
                t!("pusta opcja (podwójny albo końcowy „·”)", "empty option (a double or trailing “·”)")
            } else {
                t!("„{p}”: opcja ma postać „nazwa: wartość”", "“{p}”: an option has the form “name: value”")
            };
            diags.push(Diagnostic::new("IMD-006", no, msg));
            continue;
        };
        let (name, value) = (name.trim(), value.trim());
        let Some((option, _)) = lookup(name, &[Term::StubOption, Term::ColumnsOption]) else {
            let hint = match name {
                "zaslepka" | "Zaślepka" | "Zaslepka" => t!(" (czy chodziło o „zaślepka”?)", " (did you mean “zaślepka”?)"),
                "Stub" | "stubs" => t!(" (czy chodziło o „stub”?)", " (did you mean “stub”?)"),
                "kolumna" | "Kolumny" => t!(" (czy chodziło o „kolumny”?)", " (did you mean “kolumny”?)"),
                "column" | "Columns" => t!(" (czy chodziło o „columns”?)", " (did you mean “columns”?)"),
                _ => String::new(),
            };
            let standard = super::STANDARD;
            let (stub_pl, stub_en) = (stub_option(Lang::Pl), stub_option(Lang::En));
            let (col_pl, col_en) = (spell(Term::ColumnsOption, Lang::Pl), spell(Term::ColumnsOption, Lang::En));
            diags.push(Diagnostic::new(
                "IMD-006",
                no,
                t!(
                    "nieznana opcja „{name}”{hint}; opcje {standard}: {stub_pl} ({stub_en}), {col_pl} ({col_en})",
                    "unknown option “{name}”{hint}; the options of {standard}: {stub_en} ({stub_pl}), {col_en} ({col_pl})"
                ),
            ));
            continue;
        };
        if seen.contains(&option) {
            diags.push(Diagnostic::new(
                "IMD-009",
                no,
                t!("opcja „{name}” podana więcej niż raz", "option “{name}” is given more than once"),
            ));
            continue;
        }
        seen.push(option);
        let allowed = match option {
            Term::StubOption => (keyword == Keyword::If && block) || keyword == Keyword::Row,
            _ => keyword == Keyword::Table,
        };
        if !allowed {
            let (stub_name, if_word, row_word) = (stub_option(lang), Keyword::If.word_in(lang), Keyword::Row.word_in(lang));
            let (columns_name, table_word) = (spell(Term::ColumnsOption, lang), Keyword::Table.word_in(lang));
            let where_ = match option {
                Term::StubOption => t!(
                    "„{stub_name}” przysługuje tylko blokowemu {if_word} i dyrektywie {row_word}",
                    "“{stub_name}” belongs only to a block {if_word} and to {row_word}"
                ),
                _ => t!(
                    "„{columns_name}” przysługuje tylko dyrektywie {table_word}",
                    "“{columns_name}” belongs only to {table_word}"
                ),
            };
            diags.push(Diagnostic::new(
                "IMD-008",
                no,
                t!("{where_}; tu stoi przy {word}{place}", "{where_}; here it stands with {word}{place}"),
            ));
            continue;
        }
        match option {
            Term::StubOption => {
                stub = match lookup(value, &[Term::Number, Term::Title, Term::NoStub]) {
                    Some((Term::Number, _)) => Some(Stub::Number),
                    Some((Term::Title, _)) => Some(Stub::Title),
                    Some(_) => Some(Stub::None),
                    None => {
                        let hint = if value == "tytul" {
                            t!(" (czy chodziło o „tytuł”?)", " (did you mean “tytuł”?)")
                        } else {
                            String::new()
                        };
                        let allowed = [Stub::Number, Stub::Title, Stub::None].map(|s| s.word_in(lang)).join(", ");
                        diags.push(Diagnostic::new(
                            "IMD-007",
                            no,
                            t!("„{name}: {value}”{hint}; dozwolone: {allowed}", "“{name}: {value}”{hint}; allowed: {allowed}"),
                        ));
                        continue;
                    }
                };
                let stub_word = stub.expect("set above").word_in(lang);
                canonical_opts.push(format!("{}: {stub_word}", stub_option(lang)));
            }
            _ => {
                if lookup(value, &[Term::Level]).is_none() {
                    let allowed = spell(Term::Level, lang);
                    diags.push(Diagnostic::new(
                        "IMD-007",
                        no,
                        t!("„{name}: {value}”; dozwolone: {allowed}", "“{name}: {value}”; allowed: {allowed}"),
                    ));
                    continue;
                }
                level_columns = true;
                canonical_opts.push(columns_option(lang));
            }
        }
    }
    let mut expr = None;
    if keyword.takes_expression() {
        if expr_text.is_empty() {
            diags.push(Diagnostic::new(
                "IMD-010",
                no,
                t!(
                    "{word} wymaga wyrażenia, np. „⟦{word} plan == Premium⟧”",
                    "{word} needs an expression, e.g. “⟦{word} plan == Premium⟧”"
                ),
            ));
        } else {
            match expr::parse(&expr_text) {
                Ok(e) => expr = Some(e),
                Err(e) => diags.push(Diagnostic::new("IMD-401", no, t!("„{expr_text}”: {e}", "“{expr_text}”: {e}"))),
            }
        }
    } else if !expr_text.is_empty() {
        diags.push(Diagnostic::new(
            "IMD-011",
            no,
            t!("{word} nie przyjmuje wyrażenia (jest „{expr_text}”)", "{word} takes no expression (found “{expr_text}”)"),
        ));
    }
    if keyword == Keyword::Table && !level_columns && !seen.contains(&Term::ColumnsOption) {
        let columns = columns_option(lang);
        diags.push(Diagnostic::new(
            "IMD-305",
            no,
            t!(
                "{word} wymaga opcji „{columns}”: ⟦{word} · {columns}⟧",
                "{word} needs the option “{columns}”: ⟦{word} · {columns}⟧"
            ),
        ));
    }
    let ok = diags.len() == before;
    if ok {
        let mut canon = String::from(OPEN);
        canon.push_str(word);
        if let Some(e) = &expr {
            canon.push(' ');
            canon.push_str(&e.canonical());
        }
        for o in &canonical_opts {
            canon.push_str(" · ");
            canon.push_str(o);
        }
        canon.push(CLOSE);
        if canon != raw {
            diags.push(Diagnostic::new(
                "IMD-005",
                no,
                t!("„{raw}”: zapis kanoniczny to „{canon}”", "“{raw}”: the canonical spelling is “{canon}”"),
            ));
        }
    }
    Some(Directive {
        keyword,
        lang,
        expr_text,
        expr,
        stub,
        raw: raw.to_string(),
        line: no,
        span,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::with_lang;

    fn codes(diags: &[Diagnostic]) -> Vec<&'static str> {
        diags.iter().map(|d| d.code).collect()
    }

    fn read_one(raw: &str, block: bool) -> (Option<Directive>, Vec<&'static str>) {
        let mut diags = Vec::new();
        let d = read(raw, 1, 0..raw.len(), block, &mut diags);
        (d, codes(&diags))
    }

    fn messages(raw: &str, block: bool) -> Vec<String> {
        let mut diags = Vec::new();
        read(raw, 1, 0..raw.len(), block, &mut diags);
        diags.into_iter().map(|d| d.message).collect()
    }

    #[test]
    fn test_read_canonical_directives_in_both_languages() {
        for (raw, block) in [
            ("⟦JEŻELI plan >= Standard⟧", true),
            ("⟦JEŻELI plan >= Standard · zaślepka: numer⟧", true),
            ("⟦JEŻELI express · zaślepka: tytuł⟧", true),
            ("⟦ALBO JEŻELI delivery == Pickup⟧", false),
            ("⟦W PRZECIWNYM RAZIE⟧", false),
            ("⟦KONIEC⟧", true),
            ("⟦WIERSZ express · zaślepka: numer⟧", false),
            ("⟦TABELA · kolumny: poziom⟧", true),
            ("⟦IF plan >= Standard⟧", true),
            ("⟦IF plan >= Standard · stub: number⟧", true),
            ("⟦IF express · stub: title⟧", true),
            ("⟦ELSE IF delivery == Pickup⟧", false),
            ("⟦ELSE⟧", false),
            ("⟦END⟧", true),
            ("⟦ROW express · stub: number⟧", false),
            ("⟦TABLE · columns: level⟧", true),
        ] {
            let (d, c) = read_one(raw, block);
            assert!(c.is_empty(), "{raw}: {c:?}");
            assert!(d.is_some());
        }
        let (d, _) = read_one("⟦JEŻELI plan >= Standard · zaślepka: brak⟧", true);
        let d = d.unwrap();
        assert_eq!((d.keyword, d.stub, d.expr_text.as_str(), d.lang), (Keyword::If, Some(Stub::None), "plan >= Standard", Lang::Pl));
        let (d, _) = read_one("⟦IF plan >= Standard · stub: none⟧", true);
        let d = d.unwrap();
        assert_eq!((d.keyword, d.stub, d.expr_text.as_str(), d.lang), (Keyword::If, Some(Stub::None), "plan >= Standard", Lang::En));
        // ELSE IF is read as one keyword, not as ELSE followed by text.
        assert_eq!(read_one("⟦ELSE IF x⟧", false).0.unwrap().keyword, Keyword::ElseIf);
        assert_eq!(read_one("⟦ELSE⟧", false).0.unwrap().keyword, Keyword::Else);
    }

    #[test]
    fn test_read_reports_each_problem() {
        let cases: &[(&str, bool, &[&str])] = &[
            ("⟦JEZELI x⟧", false, &["IMD-002"]),
            ("⟦jeżeli x⟧", false, &["IMD-002"]),
            ("⟦if x⟧", false, &["IMD-002"]),
            ("⟦JEŻELIx⟧", false, &["IMD-002"]),
            ("⟦ELSEIF x⟧", false, &["IMD-002"]),
            ("⟦JEŻELI  plan >= Standard⟧", true, &["IMD-005"]),
            ("⟦JEŻELI plan>=Standard⟧", true, &["IMD-005"]),
            ("⟦JEŻELI x·zaślepka:numer⟧", true, &["IMD-005"]),
            ("⟦JEŻELI x ⟧", true, &["IMD-005"]),
            ("⟦IF x · zaślepka: numer⟧", true, &["IMD-005"]),
            ("⟦JEŻELI x · stub: number⟧", true, &["IMD-005"]),
            ("⟦JEŻELI x · zaślepka: number⟧", true, &["IMD-005"]),
            ("⟦TABLE · kolumny: poziom⟧", true, &["IMD-005"]),
            ("⟦JEŻELI x · kolor: czerwony⟧", true, &["IMD-006"]),
            ("⟦JEŻELI x · zaslepka: numer⟧", true, &["IMD-006"]),
            ("⟦JEŻELI x · · zaślepka: numer⟧", true, &["IMD-006"]),
            ("⟦JEŻELI x · zaślepka numer⟧", true, &["IMD-006"]),
            ("⟦JEŻELI x · zaślepka: nic⟧", true, &["IMD-007"]),
            ("⟦TABELA · kolumny: wszystkie⟧", true, &["IMD-007"]),
            ("⟦TABLE · columns: all⟧", true, &["IMD-007"]),
            ("⟦JEŻELI x · zaślepka: numer⟧", false, &["IMD-008"]),
            ("⟦IF x · stub: number⟧", false, &["IMD-008"]),
            ("⟦ALBO JEŻELI x · zaślepka: numer⟧", true, &["IMD-008"]),
            ("⟦JEŻELI x · kolumny: poziom⟧", true, &["IMD-008"]),
            ("⟦JEŻELI x · zaślepka: numer · zaślepka: brak⟧", true, &["IMD-009"]),
            ("⟦IF x · stub: number · zaślepka: brak⟧", true, &["IMD-009"]),
            ("⟦JEŻELI⟧", true, &["IMD-010"]),
            ("⟦IF⟧", true, &["IMD-010"]),
            ("⟦WIERSZ · zaślepka: numer⟧", false, &["IMD-010"]),
            ("⟦KONIEC x⟧", true, &["IMD-011"]),
            ("⟦END x⟧", true, &["IMD-011"]),
            ("⟦W PRZECIWNYM RAZIE plan == Basic⟧", false, &["IMD-011"]),
            ("⟦TABELA⟧", true, &["IMD-305"]),
            ("⟦TABLE⟧", true, &["IMD-305"]),
            ("⟦JEŻELI plan = Premium⟧", true, &["IMD-401"]),
        ];
        for (raw, block, expected) in cases {
            let (_, c) = read_one(raw, *block);
            assert_eq!(&c, expected, "{raw}");
        }
    }

    #[test]
    fn test_canonical_form_is_in_the_keyword_language() {
        with_lang(Lang::Pl, || {
            assert_eq!(
                messages("⟦IF x · zaślepka: numer⟧", true),
                ["„⟦IF x · zaślepka: numer⟧”: zapis kanoniczny to „⟦IF x · stub: number⟧”"]
            );
            assert_eq!(
                messages("⟦JEŻELI x·stub:title⟧", true),
                ["„⟦JEŻELI x·stub:title⟧”: zapis kanoniczny to „⟦JEŻELI x · zaślepka: tytuł⟧”"]
            );
        });
        with_lang(Lang::En, || {
            assert_eq!(
                messages("⟦TABLE · kolumny: poziom⟧", true),
                ["“⟦TABLE · kolumny: poziom⟧”: the canonical spelling is “⟦TABLE · columns: level⟧”"]
            );
        });
    }

    #[test]
    fn test_messages_in_both_languages() {
        with_lang(Lang::Pl, || {
            assert_eq!(messages("⟦JEŻELI⟧", true), ["JEŻELI wymaga wyrażenia, np. „⟦JEŻELI plan == Premium⟧”"]);
            assert_eq!(messages("⟦KONIEC x⟧", true), ["KONIEC nie przyjmuje wyrażenia (jest „x”)"]);
            assert_eq!(messages("⟦JEŻELI x · zaślepka: tytul⟧", true), ["„zaślepka: tytul” (czy chodziło o „tytuł”?); dozwolone: numer, tytuł, brak"]);
            assert_eq!(
                messages("⟦JEŻELI x · zaślepka: numer⟧", false),
                ["„zaślepka” przysługuje tylko blokowemu JEŻELI i dyrektywie WIERSZ; tu stoi przy JEŻELI (w linii)"]
            );
            assert_eq!(messages("⟦TABELA⟧", true), ["TABELA wymaga opcji „kolumny: poziom”: ⟦TABELA · kolumny: poziom⟧"]);
            let m = &messages("⟦JEZELI x⟧", false)[0];
            assert!(m.contains("(JEŻELI, ALBO JEŻELI, W PRZECIWNYM RAZIE, KONIEC, WIERSZ, TABELA albo IF, ELSE IF, ELSE, END, ROW, TABLE)"), "{m}");
            assert!(m.ends_with(" (czy chodziło o „JEŻELI”? słowa kluczowe pisze się wielkimi literami, z polskimi znakami)"), "{m}");
            assert!(messages("⟦if x⟧", false)[0].ends_with(" (czy chodziło o „IF”? słowa kluczowe pisze się wielkimi literami)"));
            assert!(messages("⟦ALBO⟧", false)[0].ends_with(" (czy chodziło o „ALBO JEŻELI”?)"));
        });
        with_lang(Lang::En, || {
            assert_eq!(messages("⟦IF⟧", true), ["IF needs an expression, e.g. “⟦IF plan == Premium⟧”"]);
            assert_eq!(messages("⟦END x⟧", true), ["END takes no expression (found “x”)"]);
            assert_eq!(
                messages("⟦IF x · stub: number⟧", false),
                ["“stub” belongs only to a block IF and to ROW; here it stands with IF (inline)"]
            );
            assert_eq!(messages("⟦TABLE⟧", true), ["TABLE needs the option “columns: level”: ⟦TABLE · columns: level⟧"]);
            assert!(messages("⟦end⟧", false)[0].ends_with(" (did you mean “END”? keywords are written in capital letters)"));
            assert!(messages("⟦ELSEIF x⟧", false)[0].ends_with(" (did you mean “ELSE IF”?)"));
            assert_eq!(messages("⟦IF plan = Premium⟧", true), ["“plan = Premium”: column 6: a single “=”; a comparison is written “==”"]);
        });
    }

    fn kinds(text: &str) -> (Vec<LineKind>, Vec<&'static str>) {
        let s = scan(text);
        let c = codes(&s.diagnostics);
        (s.kinds, c)
    }

    #[test]
    fn test_block_lines_and_their_shape() {
        let (k, c) = kinds("> 🔀 ⟦JEŻELI plan >= Standard⟧\n\n   > 🔀 ⟦KONIEC⟧\n\n> 🔀 ⟦IF express⟧\n");
        assert!(c.is_empty(), "{c:?}");
        assert!(matches!(&k[0], LineKind::Block { indent: 0, recovered: false, .. }));
        assert!(matches!(&k[2], LineKind::Block { indent: 3, .. }));
        assert!(matches!(&k[4], LineKind::Block { directive: Directive { lang: Lang::En, .. }, .. }));
        for bad in [
            ">  🔀 ⟦KONIEC⟧",
            ">🔀 ⟦KONIEC⟧",
            "> 🔀⟦KONIEC⟧",
            "> 🔀  ⟦END⟧",
            "> 🔀\u{FE0F} ⟦KONIEC⟧",
        ] {
            let (k, c) = kinds(bad);
            assert_eq!(c, ["IMD-004"], "{bad:?}");
            assert!(matches!(&k[0], LineKind::Block { recovered: true, .. }), "{bad:?}");
        }
        for (bad, code) in [
            ("> 🔀 a note", "IMD-004"),
            ("> 🔀 tekst ⟦KONIEC⟧", "IMD-004"),
            ("> 🔀 ⟦KONIEC⟧ tekst", "IMD-004"),
            ("> 🔀 ⟦KONIEC⟧⟦KONIEC⟧", "IMD-004"),
            ("> 🔀 ⟦KONIEC", "IMD-001"),
            ("> 🔀 ⟦KONIECZNIE⟧", "IMD-002"),
            ("> 🔀 ⟦WIERSZ x⟧", "IMD-306"),
            ("> 🔀 ⟦ROW x⟧", "IMD-306"),
        ] {
            let (k, c) = kinds(bad);
            assert_eq!(c, [code], "{bad:?}");
            assert!(matches!(&k[0], LineKind::BadBlock), "{bad:?}");
        }
    }

    #[test]
    fn test_tab_indentation() {
        // At the top level a tab makes an indented code block: not a directive.
        let (k, c) = kinds("\t> 🔀 ⟦KONIEC⟧\n");
        assert!(c.is_empty() && matches!(k[0], LineKind::Code));
        // Inside a list item it is a blockquote, and the tab breaks the shape.
        let (k, c) = kinds("1. item\n\n\t> 🔀 ⟦KONIEC⟧\n");
        assert_eq!(c, ["IMD-004"]);
        assert!(matches!(&k[2], LineKind::Block { recovered: true, .. }));
    }

    #[test]
    fn test_text_tokens_and_stray_brackets() {
        let (k, c) = kinds("a⟦JEŻELI x⟧b⟦KONIEC⟧c d⟦IF x⟧e⟦END⟧\n");
        assert!(c.is_empty());
        let LineKind::Text { tokens } = &k[0] else { panic!() };
        assert_eq!(tokens.len(), 4);
        assert_eq!(kinds("a ⟦JEŻELI x b\n").1, ["IMD-001"]);
        assert_eq!(kinds("a ⟦JEŻELI x ⟦KONIEC⟧\n").1, ["IMD-001"]);
        assert_eq!(kinds("a ⟧ b\n").1, ["IMD-003"]);
        assert_eq!(kinds("a ⟦WHEN x⟧ b\n").1, ["IMD-002"]);
    }

    #[test]
    fn test_code_is_never_lexed() {
        let text = "`⟦JEŻELI x⟧` and ``⟧``\n\n```md\n> 🔀 ⟦IF⟧\n⟦broken\n```\n\n    > 🔀 ⟦KONIEC⟧\n\n<!-- ⟦END⟧ -->\n";
        let (k, c) = kinds(text);
        assert!(c.is_empty(), "{c:?}");
        let LineKind::Text { tokens } = &k[0] else { panic!() };
        assert!(tokens.is_empty());
        assert!(matches!(k[3], LineKind::Code));
        assert!(matches!(k[7], LineKind::Code));
        assert!(matches!(k[9], LineKind::Code));
    }

    #[test]
    fn test_line_of() {
        let s = scan("a\nb\nc");
        assert_eq!(s.line_of(0), 1);
        assert_eq!(s.line_of(2), 2);
        assert_eq!(s.line_of(4), 3);
    }
}
