//! ITA-MD expressions: the condition after `JEŻELI` / `IF`, `ALBO JEŻELI` /
//! `ELSE IF` and `WIERSZ` / `ROW`.
//!
//! ```text
//! expression   = alternative
//! alternative  = conjunction { "or" conjunction }
//! conjunction  = negation { "and" negation }
//! negation     = "not" negation | comparison
//! comparison   = term [ operator term | "in" list | "not" "in" list ]
//! term         = fact | constant | "True" | "False" | "(" expression ")"
//! list         = "[" constant { "," constant } "]"
//! ```
//!
//! An identifier that starts with an upper-case letter is a constant (it
//! stands for its own name), any other identifier is a fact. A bare fact
//! means "true" (logical fact) or "not empty" (text fact), equality never
//! errors, and ordering is defined only between the levels of the settings
//! (by their listed order, never by string order).

use std::collections::BTreeMap;
use std::fmt;

use super::diag::Diagnostic;
use super::settings::Settings;
use super::vocab::{FactType, Vocabulary};
use crate::i18n::{self, Lang};
use crate::t;

/// True if `name` is a constant: it starts with an upper-case letter
/// (`Premium`, `Courier`); a fact starts with a lower-case letter or `_`.
pub fn is_constant(name: &str) -> bool {
    name.chars().next().is_some_and(char::is_uppercase)
}

/// A comparison operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl CmpOp {
    fn symbol(self) -> &'static str {
        match self {
            CmpOp::Eq => "==",
            CmpOp::Ne => "!=",
            CmpOp::Lt => "<",
            CmpOp::Le => "<=",
            CmpOp::Gt => ">",
            CmpOp::Ge => ">=",
        }
    }

    fn human(self) -> &'static str {
        match self {
            CmpOp::Eq => "=",
            CmpOp::Ne => "≠",
            CmpOp::Lt => "<",
            CmpOp::Le => "≤",
            CmpOp::Gt => ">",
            CmpOp::Ge => "≥",
        }
    }

    fn is_ordering(self) -> bool {
        matches!(self, CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge)
    }
}

/// A parsed expression. Parentheses written by the author are kept as
/// [`Expr::Group`], so printing reproduces the source structure exactly.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Or(Vec<Expr>),
    And(Vec<Expr>),
    Not(Box<Expr>),
    Compare(Box<Expr>, CmpOp, Box<Expr>),
    In { item: Box<Expr>, list: Vec<String>, negated: bool },
    Fact(String),
    Const(String),
    Bool(bool),
    Group(Box<Expr>),
}

/// A syntax error with its 1-based character column within the expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprError {
    pub column: usize,
    pub message: String,
}

impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}: {}", i18n::pick("kolumna", "column"), self.column, self.message)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Ident(String),
    And,
    Or,
    Not,
    In,
    True,
    False,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Op(CmpOp),
}

/// A quoted word in the user-interface language's quotation marks.
fn quoted(s: &str) -> String {
    t!("„{s}”", "“{s}”")
}

fn describe(t: &Tok) -> String {
    quoted(match t {
        Tok::Ident(s) => s,
        Tok::And => "and",
        Tok::Or => "or",
        Tok::Not => "not",
        Tok::In => "in",
        Tok::True => "True",
        Tok::False => "False",
        Tok::LParen => "(",
        Tok::RParen => ")",
        Tok::LBracket => "[",
        Tok::RBracket => "]",
        Tok::Comma => ",",
        Tok::Op(op) => op.symbol(),
    })
}

fn tokenize(text: &str) -> Result<Vec<(Tok, usize)>, ExprError> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let err = |column: usize, message: String| Err(ExprError { column: column + 1, message });
    let letters = || {
        i18n::pick(
            "identyfikatory składają się z liter łacińskich bez znaków diakrytycznych, cyfr i „_”",
            "identifiers consist of Latin letters without diacritics, digits and “_”",
        )
    };
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        let start = i;
        let tok = match c {
            c if c.is_whitespace() => {
                i += 1;
                continue;
            }
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            '[' => Tok::LBracket,
            ']' => Tok::RBracket,
            ',' => Tok::Comma,
            '=' if next == Some('=') => {
                i += 1;
                Tok::Op(CmpOp::Eq)
            }
            '=' => return err(start, t!("pojedynczy znak „=”; porównanie zapisuje się „==”", "a single “=”; a comparison is written “==”")),
            '!' if next == Some('=') => {
                i += 1;
                Tok::Op(CmpOp::Ne)
            }
            '!' => {
                return err(
                    start,
                    t!("znak „!”; zaprzeczenie zapisuje się „not”, nierówność „!=”", "the character “!”; negation is written “not”, inequality “!=”"),
                )
            }
            '<' if next == Some('=') => {
                i += 1;
                Tok::Op(CmpOp::Le)
            }
            '<' => Tok::Op(CmpOp::Lt),
            '>' if next == Some('=') => {
                i += 1;
                Tok::Op(CmpOp::Ge)
            }
            '>' => Tok::Op(CmpOp::Gt),
            '&' => return err(start, t!("znak „&”; koniunkcję zapisuje się „and”", "the character “&”; a conjunction is written “and”")),
            '|' => return err(start, t!("znak „|”; alternatywę zapisuje się „or”", "the character “|”; an alternative is written “or”")),
            '"' | '\'' | '„' | '”' | '“' => {
                return err(
                    start,
                    t!("cudzysłów; stałe i fakty zapisuje się bez cudzysłowu", "a quotation mark; constants and facts are written without quotation marks"),
                )
            }
            '≥' | '≤' | '≠' => {
                return err(start, t!("znak „{c}”; w wyrażeniu używa się „>=”, „<=”, „!=”", "the character “{c}”; expressions use “>=”, “<=”, “!=”"))
            }
            c if c.is_ascii_digit() => {
                return err(
                    start,
                    t!(
                        "liczba; w wyrażeniach ITA-MD nie ma liczb (stałe to np. Premium, Courier)",
                        "a number; ITA-MD expressions have no numbers (constants are e.g. Premium, Courier)"
                    ),
                )
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let mut j = i;
                while j < chars.len() && (chars[j].is_ascii_alphanumeric() || chars[j] == '_') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_alphanumeric() {
                    let bad = chars[j];
                    let why = letters();
                    return err(j, t!("znak „{bad}” w identyfikatorze; {why}", "the character “{bad}” in an identifier; {why}"));
                }
                let word: String = chars[i..j].iter().collect();
                i = j - 1;
                match word.as_str() {
                    "and" => Tok::And,
                    "or" => Tok::Or,
                    "not" => Tok::Not,
                    "in" => Tok::In,
                    "True" => Tok::True,
                    "False" => Tok::False,
                    _ => Tok::Ident(word),
                }
            }
            c if c.is_alphabetic() => {
                let why = letters();
                return err(start, t!("znak „{c}”; {why}", "the character “{c}”; {why}"));
            }
            c => return err(start, t!("niedozwolony znak „{c}”", "the character “{c}” is not allowed")),
        };
        out.push((tok, start));
        i += 1;
    }
    Ok(out)
}

/// Parse an expression. An empty text is an error (directives that take no
/// expression never call this).
pub fn parse(text: &str) -> Result<Expr, ExprError> {
    let toks = tokenize(text)?;
    let width = text.chars().count();
    if toks.is_empty() {
        return Err(ExprError { column: 1, message: t!("puste wyrażenie", "empty expression") });
    }
    let mut p = ExprParser { toks, pos: 0, width };
    let e = p.or()?;
    if let Some((t, col)) = p.toks.get(p.pos) {
        let hint = match t {
            Tok::Op(_) => t!(" (porównania nie łączą się w łańcuch; użyj „and”)", " (comparisons do not chain; use “and”)"),
            Tok::Ident(w) if ["AND", "OR", "NOT", "IN"].contains(&w.as_str()) => {
                t!(" (operatory piszemy małymi literami)", " (operators are written in lower case)")
            }
            Tok::Ident(w) if ["i", "oraz", "lub", "albo", "nie"].contains(&w.as_str()) => {
                t!(" (operatory: „and”, „or”, „not”)", " (operators: “and”, “or”, “not”)")
            }
            _ => String::new(),
        };
        let what = describe(t);
        return Err(ExprError {
            column: col + 1,
            message: t!("nadmiarowy symbol {what} po wyrażeniu{hint}", "superfluous symbol {what} after the expression{hint}"),
        });
    }
    Ok(e)
}

struct ExprParser {
    toks: Vec<(Tok, usize)>,
    pos: usize,
    width: usize,
}

impl ExprParser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|(t, _)| t)
    }

    fn column(&self) -> usize {
        self.toks.get(self.pos).map(|(_, c)| c + 1).unwrap_or(self.width + 1)
    }

    fn fail<T>(&self, message: String) -> Result<T, ExprError> {
        Err(ExprError { column: self.column(), message })
    }

    fn found(&self) -> String {
        match self.peek() {
            Some(t) => describe(t),
            None => t!("koniec wyrażenia", "the end of the expression"),
        }
    }

    fn or(&mut self) -> Result<Expr, ExprError> {
        let mut items = vec![self.and()?];
        while self.peek() == Some(&Tok::Or) {
            self.pos += 1;
            items.push(self.and()?);
        }
        Ok(if items.len() == 1 { items.pop().unwrap() } else { Expr::Or(items) })
    }

    fn and(&mut self) -> Result<Expr, ExprError> {
        let mut items = vec![self.not()?];
        while self.peek() == Some(&Tok::And) {
            self.pos += 1;
            items.push(self.not()?);
        }
        Ok(if items.len() == 1 { items.pop().unwrap() } else { Expr::And(items) })
    }

    fn not(&mut self) -> Result<Expr, ExprError> {
        if self.peek() == Some(&Tok::Not) {
            self.pos += 1;
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Result<Expr, ExprError> {
        let left = self.term()?;
        match self.peek() {
            Some(Tok::Op(op)) => {
                let op = *op;
                self.pos += 1;
                let right = self.term()?;
                Ok(Expr::Compare(Box::new(left), op, Box::new(right)))
            }
            Some(Tok::In) => {
                self.pos += 1;
                let list = self.list()?;
                Ok(Expr::In { item: Box::new(left), list, negated: false })
            }
            Some(Tok::Not) => {
                self.pos += 1;
                if self.peek() != Some(&Tok::In) {
                    let found = self.found();
                    return self.fail(t!(
                        "po „not” w tym miejscu oczekiwano „in”, jest {found}",
                        "after “not” here “in” was expected, found {found}"
                    ));
                }
                self.pos += 1;
                let list = self.list()?;
                Ok(Expr::In { item: Box::new(left), list, negated: true })
            }
            _ => Ok(left),
        }
    }

    fn term(&mut self) -> Result<Expr, ExprError> {
        let Some(tok) = self.peek().cloned() else {
            return self.fail(t!(
                "niepełne wyrażenie: oczekiwano faktu, stałej albo „(”",
                "incomplete expression: a fact, a constant or “(” was expected"
            ));
        };
        match tok {
            Tok::Ident(name) => {
                self.pos += 1;
                Ok(if is_constant(&name) { Expr::Const(name) } else { Expr::Fact(name) })
            }
            Tok::True => {
                self.pos += 1;
                Ok(Expr::Bool(true))
            }
            Tok::False => {
                self.pos += 1;
                Ok(Expr::Bool(false))
            }
            Tok::LParen => {
                self.pos += 1;
                let inner = self.or()?;
                if self.peek() != Some(&Tok::RParen) {
                    let found = self.found();
                    return self.fail(t!("oczekiwano „)”, jest {found}", "“)” was expected, found {found}"));
                }
                self.pos += 1;
                Ok(Expr::Group(Box::new(inner)))
            }
            Tok::LBracket => self.fail(t!("lista może stać tylko po „in” albo „not in”", "a list may stand only after “in” or “not in”")),
            _ => {
                let found = self.found();
                self.fail(t!("oczekiwano faktu, stałej albo „(”, jest {found}", "a fact, a constant or “(” was expected, found {found}"))
            }
        }
    }

    fn list(&mut self) -> Result<Vec<String>, ExprError> {
        if self.peek() != Some(&Tok::LBracket) {
            let found = self.found();
            return self.fail(t!("po „in” oczekiwano listy „[…]”, jest {found}", "after “in” a list “[…]” was expected, found {found}"));
        }
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            match self.peek().cloned() {
                Some(Tok::Ident(name)) if is_constant(&name) => {
                    self.pos += 1;
                    items.push(name);
                }
                Some(Tok::Ident(name)) => {
                    return self.fail(t!(
                        "„{name}” nie jest stałą; lista zawiera wyłącznie stałe",
                        "“{name}” is not a constant; a list holds constants only"
                    ))
                }
                _ => {
                    let found = self.found();
                    return self.fail(t!("oczekiwano stałej na liście, jest {found}", "a constant was expected in the list, found {found}"));
                }
            }
            match self.peek() {
                Some(Tok::Comma) => self.pos += 1,
                Some(Tok::RBracket) => {
                    self.pos += 1;
                    return Ok(items);
                }
                _ => {
                    let found = self.found();
                    return self.fail(t!("oczekiwano „,” albo „]”, jest {found}", "“,” or “]” was expected, found {found}"));
                }
            }
        }
    }
}

impl Expr {
    /// The canonical spelling: single spaces around operators, `, ` in
    /// lists, the author's parentheses kept.
    pub fn canonical(&self) -> String {
        self.print(&|n: &str| n.to_string(), None)
    }

    /// A reader-friendly rendering in the user-interface language: Polish
    /// `and` → „i”, `or` → „lub”, `not` → „nie”, `in` → „w”; English keeps
    /// the words; `>=` → „≥”, `==` → „=”. Facts are shown by their
    /// vocabulary label when `label` knows one.
    pub fn humanize(&self, label: &dyn Fn(&str) -> Option<String>) -> String {
        self.print(&|n: &str| label(n).unwrap_or_else(|| n.to_string()), Some(i18n::lang()))
    }

    fn print(&self, name: &dyn Fn(&str) -> String, human: Option<Lang>) -> String {
        let join = |items: &[Expr], sep: &str| {
            items.iter().map(|e| e.print(name, human)).collect::<Vec<_>>().join(sep)
        };
        // (and, or, not, in, not in, true, false) of the rendering.
        let words: [&str; 7] = match human {
            None => ["and", "or", "not", "in", "not in", "True", "False"],
            Some(Lang::Pl) => ["i", "lub", "nie", "w", "nie w", "prawda", "fałsz"],
            Some(Lang::En) => ["and", "or", "not", "in", "not in", "true", "false"],
        };
        match self {
            Expr::Or(items) => join(items, &format!(" {} ", words[1])),
            Expr::And(items) => join(items, &format!(" {} ", words[0])),
            Expr::Not(inner) => format!("{} {}", words[2], inner.print(name, human)),
            Expr::Compare(l, op, r) => format!(
                "{} {} {}",
                l.print(name, human),
                if human.is_some() { op.human() } else { op.symbol() },
                r.print(name, human)
            ),
            Expr::In { item, list, negated } => {
                let word = if *negated { words[4] } else { words[3] };
                if human.is_some() {
                    format!("{} {word} {{{}}}", item.print(name, human), list.join(", "))
                } else {
                    format!("{} {word} [{}]", item.print(name, human), list.join(", "))
                }
            }
            Expr::Fact(n) => name(n),
            Expr::Const(c) => c.clone(),
            Expr::Bool(b) => (if *b { words[5] } else { words[6] }).to_string(),
            Expr::Group(inner) => format!("({})", inner.print(name, human)),
        }
    }

    /// Every fact name the expression reads, in order of appearance.
    pub fn facts(&self) -> Vec<&str> {
        let mut out = Vec::new();
        self.collect(&mut out, false);
        out
    }

    /// Every constant the expression names (lists included), in order of
    /// appearance.
    pub fn constants(&self) -> Vec<&str> {
        let mut out = Vec::new();
        self.collect(&mut out, true);
        out
    }

    fn collect<'a>(&'a self, out: &mut Vec<&'a str>, constants: bool) {
        match self {
            Expr::Or(items) | Expr::And(items) => items.iter().for_each(|e| e.collect(out, constants)),
            Expr::Not(inner) | Expr::Group(inner) => inner.collect(out, constants),
            Expr::Compare(l, _, r) => {
                l.collect(out, constants);
                r.collect(out, constants);
            }
            Expr::In { item, list, .. } => {
                item.collect(out, constants);
                if constants {
                    out.extend(list.iter().map(String::as_str));
                }
            }
            Expr::Fact(n) if !constants => out.push(n),
            Expr::Const(c) if constants => out.push(c),
            Expr::Fact(_) | Expr::Const(_) | Expr::Bool(_) => {}
        }
    }
}

/// The value of a fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Bool(bool),
    /// A text fact; the empty text means "not set".
    Text(String),
}

impl Value {
    fn truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Text(s) => !s.is_empty(),
        }
    }
}

/// A fact set: the facts of one configuration, by name.
pub type Facts = BTreeMap<String, Value>;

/// Why an expression could not be evaluated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvalError {
    /// The expression reads a fact the fact set does not have (IMD-503).
    MissingFact(String),
    /// An ordering comparison between values that are not both levels
    /// (IMD-604).
    Ordering(String, String),
}

impl EvalError {
    /// This error as a catalogue diagnostic at `line`; `levels` are the
    /// levels of the settings the evaluation used.
    pub fn diagnostic(&self, line: usize, expr_text: &str, levels: &[String]) -> Diagnostic {
        match self {
            EvalError::MissingFact(name) => Diagnostic::new(
                "IMD-503",
                line,
                t!(
                    "wyrażenie „{expr_text}” czyta fakt „{name}”, którego nie ma w zestawie faktów",
                    "expression “{expr_text}” reads fact “{name}”, which the fact set does not have"
                ),
            ),
            EvalError::Ordering(a, b) => {
                let why = if levels.is_empty() {
                    t!("poziomy nie są zdefiniowane w itamd.json", "no levels are defined in itamd.json")
                } else {
                    let levels = levels.join(", ");
                    t!("kolejność jest określona tylko między poziomami: {levels}", "order is defined only between the levels: {levels}")
                };
                Diagnostic::new(
                    "IMD-604",
                    line,
                    t!(
                        "wyrażenie „{expr_text}” porównuje kolejność wartości „{a}” i „{b}”; {why}",
                        "expression “{expr_text}” compares the order of the values “{a}” and “{b}”; {why}"
                    ),
                )
            }
        }
    }
}

fn show(v: &Value) -> String {
    match v {
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Text(s) => s.clone(),
    }
}

impl Expr {
    /// Evaluate against `facts`, ordering by `levels` (lowest first). Every
    /// operand of `and`/`or` is evaluated (no short-circuit), so a missing
    /// fact is reported even where it would not change the result.
    pub fn eval(&self, facts: &Facts, levels: &[String]) -> Result<bool, EvalError> {
        Ok(self.value(facts, levels)?.truthy())
    }

    fn value(&self, facts: &Facts, levels: &[String]) -> Result<Value, EvalError> {
        Ok(match self {
            Expr::Or(items) => {
                let vals = items.iter().map(|e| e.value(facts, levels)).collect::<Result<Vec<_>, _>>()?;
                Value::Bool(vals.iter().any(Value::truthy))
            }
            Expr::And(items) => {
                let vals = items.iter().map(|e| e.value(facts, levels)).collect::<Result<Vec<_>, _>>()?;
                Value::Bool(vals.iter().all(Value::truthy))
            }
            Expr::Not(inner) => Value::Bool(!inner.value(facts, levels)?.truthy()),
            Expr::Compare(l, op, r) => {
                let (a, b) = (l.value(facts, levels)?, r.value(facts, levels)?);
                let result = if op.is_ordering() {
                    let rank = |v: &Value| match v {
                        Value::Text(s) => levels.iter().position(|t| t == s),
                        Value::Bool(_) => None,
                    };
                    let (Some(x), Some(y)) = (rank(&a), rank(&b)) else {
                        return Err(EvalError::Ordering(show(&a), show(&b)));
                    };
                    match op {
                        CmpOp::Lt => x < y,
                        CmpOp::Le => x <= y,
                        CmpOp::Gt => x > y,
                        _ => x >= y,
                    }
                } else {
                    (a == b) == (*op == CmpOp::Eq)
                };
                Value::Bool(result)
            }
            Expr::In { item, list, negated } => {
                let found = match item.value(facts, levels)? {
                    Value::Text(s) => list.contains(&s),
                    Value::Bool(_) => false,
                };
                Value::Bool(found != *negated)
            }
            Expr::Fact(name) => facts.get(name).cloned().ok_or_else(|| EvalError::MissingFact(name.clone()))?,
            Expr::Const(c) => Value::Text(c.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Group(inner) => inner.value(facts, levels)?,
        })
    }
}

/// Static checks of one expression: unknown fact names (with a vocabulary),
/// ordering outside the levels, constants outside a fact's domain, and
/// constants outside the known ones (when any are known).
pub(crate) fn check(expr: &Expr, vocab: Option<&Vocabulary>, settings: Option<&Settings>, line: usize, out: &mut Vec<Diagnostic>) {
    if let Some(v) = vocab {
        for name in expr.facts() {
            if v.get(name).is_none() {
                let vocabulary = v.display_name();
                out.push(Diagnostic::new(
                    "IMD-402",
                    line,
                    t!("„{name}” nie jest faktem słownika „{vocabulary}”", "“{name}” is not a fact of the vocabulary “{vocabulary}”"),
                ));
            }
        }
    }
    let s = Settings::or_none(settings);
    let mut known: Vec<&str> = s.constants.iter().chain(&s.levels).map(String::as_str).collect();
    if let Some(v) = vocab {
        known.extend(v.constants());
    }
    if !known.is_empty() {
        let mut reported: Vec<&str> = Vec::new();
        for c in expr.constants() {
            if !known.contains(&c) && !reported.contains(&c) {
                reported.push(c);
                let mut list: Vec<&str> = known.clone();
                list.sort_unstable();
                list.dedup();
                let list = list.join(", ");
                out.push(Diagnostic::new(
                    "IMD-404",
                    line,
                    t!(
                        "„{c}” wygląda na stałą, ale nie należy do znanych stałych ({list}); jest porównywana jak tekst „{c}”",
                        "“{c}” looks like a constant, but it is not one of the known constants ({list}); it is compared as the text “{c}”"
                    ),
                ));
            }
        }
    }
    check_types(expr, vocab, s, line, out);
}

/// The type of a term, as far as it can be known statically.
enum Kind<'a> {
    Level,
    Logical,
    Enum,
    Const(&'a str),
    Unknown,
}

fn kind_of<'a>(e: &'a Expr, vocab: Option<&'a Vocabulary>) -> Kind<'a> {
    match e {
        Expr::Const(c) => Kind::Const(c),
        Expr::Bool(_) => Kind::Logical,
        Expr::Fact(name) => match vocab.and_then(|v| v.get(name)).map(|d| &d.kind) {
            Some(FactType::Level) => Kind::Level,
            Some(FactType::Logical) => Kind::Logical,
            Some(FactType::Enum(_)) => Kind::Enum,
            None => Kind::Unknown,
        },
        Expr::Group(inner) => kind_of(inner, vocab),
        Expr::Or(_) | Expr::And(_) | Expr::Not(_) | Expr::Compare(..) | Expr::In { .. } => Kind::Logical,
    }
}

fn check_types(expr: &Expr, vocab: Option<&Vocabulary>, settings: &Settings, line: usize, out: &mut Vec<Diagnostic>) {
    match expr {
        Expr::Or(items) | Expr::And(items) => items.iter().for_each(|e| check_types(e, vocab, settings, line, out)),
        Expr::Not(inner) | Expr::Group(inner) => check_types(inner, vocab, settings, line, out),
        Expr::Compare(l, op, r) => {
            check_types(l, vocab, settings, line, out);
            check_types(r, vocab, settings, line, out);
            let text = expr.canonical();
            if op.is_ordering() {
                if !settings.has_levels() {
                    out.push(Diagnostic::new(
                        "IMD-403",
                        line,
                        t!(
                            "„{text}”: poziomy nie są zdefiniowane w itamd.json; porównania <, <=, >, >= wymagają poziomów",
                            "“{text}”: no levels are defined in itamd.json; the comparisons <, <=, >, >= need levels"
                        ),
                    ));
                    return;
                }
                let why: Vec<String> = [l, r]
                    .into_iter()
                    .filter_map(|side| match kind_of(side, vocab) {
                        Kind::Level | Kind::Unknown => None,
                        Kind::Const(c) if settings.rank(c).is_some() => None,
                        Kind::Const(c) => Some(t!("stała „{c}” nie jest poziomem", "the constant “{c}” is not a level")),
                        Kind::Logical => {
                            let x = side.canonical();
                            Some(t!("„{x}” jest wartością logiczną", "“{x}” is a logical value"))
                        }
                        Kind::Enum => {
                            let x = side.canonical();
                            Some(t!("fakt „{x}” nie jest poziomem", "the fact “{x}” is not a level"))
                        }
                    })
                    .collect();
                if !why.is_empty() {
                    let (why, levels) = (why.join(", "), settings.levels.join(", "));
                    out.push(Diagnostic::new(
                        "IMD-403",
                        line,
                        t!(
                            "„{text}”: {why}; porównania <, <=, >, >= są dozwolone tylko między poziomami ({levels})",
                            "“{text}”: {why}; the comparisons <, <=, >, >= are allowed only between levels ({levels})"
                        ),
                    ));
                }
            } else {
                for (fact, other) in [(l, r), (r, l)] {
                    if let (Expr::Fact(name), Kind::Const(c)) = (fact.as_ref(), kind_of(other, vocab)) {
                        domain_check(name, &[c], vocab, settings, &text, line, out);
                    }
                }
            }
        }
        Expr::In { item, list, .. } => {
            if let Expr::Fact(name) = item.as_ref() {
                let consts: Vec<&str> = list.iter().map(String::as_str).collect();
                domain_check(name, &consts, vocab, settings, &expr.canonical(), line, out);
            }
        }
        Expr::Fact(_) | Expr::Const(_) | Expr::Bool(_) => {}
    }
}

fn domain_check(
    name: &str,
    consts: &[&str],
    vocab: Option<&Vocabulary>,
    settings: &Settings,
    text: &str,
    line: usize,
    out: &mut Vec<Diagnostic>,
) {
    let Some(def) = vocab.and_then(|v| v.get(name)) else { return };
    let domain: Vec<&str> = match &def.kind {
        // Without levels the vocabulary itself is reported (IMD-501).
        FactType::Level if !settings.has_levels() => return,
        FactType::Level => settings.levels.iter().map(String::as_str).collect(),
        FactType::Enum(values) => values.iter().map(String::as_str).collect(),
        FactType::Logical => Vec::new(),
    };
    for c in consts {
        if !domain.contains(c) {
            let why = if matches!(def.kind, FactType::Logical) {
                t!(
                    "fakt „{name}” jest logiczny i nigdy nie jest równy stałej „{c}”",
                    "the fact “{name}” is logical and never equals the constant “{c}”"
                )
            } else {
                let domain = domain.join(", ");
                t!(
                    "stała „{c}” nie należy do dziedziny faktu „{name}” ({domain})",
                    "the constant “{c}” is not in the domain of the fact “{name}” ({domain})"
                )
            };
            out.push(Diagnostic::new(
                "IMD-405",
                line,
                t!("„{text}”: {why}; warunek nie może być spełniony", "“{text}”: {why}; the condition can never hold"),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::with_lang;

    fn facts(pairs: &[(&str, Value)]) -> Facts {
        pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
    }

    fn t(s: &str) -> Value {
        Value::Text(s.to_string())
    }

    fn levels() -> Vec<String> {
        ["Basic", "Standard", "Premium"].map(String::from).to_vec()
    }

    fn settings() -> Settings {
        Settings::parse(r#"{"levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}, "constants": ["Express"]}"#).unwrap()
    }

    #[test]
    fn test_constants_start_with_a_capital() {
        for c in ["Premium", "Courier", "T4", "L2", "Ąbc", "X_1"] {
            assert!(is_constant(c), "{c}");
        }
        for c in ["plan", "express", "_x", "t1", ""] {
            assert!(!is_constant(c), "{c}");
        }
        assert_eq!(parse("plan == Premium").unwrap(), Expr::Compare(Box::new(Expr::Fact("plan".into())), CmpOp::Eq, Box::new(Expr::Const("Premium".into()))));
    }

    #[test]
    fn test_parse_precedence_and_canonical_roundtrip() {
        for src in [
            "plan >= Standard",
            "express and not gift_wrap",
            "express or insured or tracked",
            "delivery in [Courier, Pickup]",
            "delivery not in [Pickup]",
            "(express or insured) and plan == Basic",
            "not plan == Basic",
            "True",
        ] {
            assert_eq!(parse(src).unwrap().canonical(), src);
        }
        // `and` binds tighter than `or`.
        assert_eq!(
            parse("a or b and c").unwrap(),
            Expr::Or(vec![
                Expr::Fact("a".into()),
                Expr::And(vec![Expr::Fact("b".into()), Expr::Fact("c".into())])
            ])
        );
        // `not` covers the whole comparison.
        assert!(matches!(parse("not plan == Basic").unwrap(), Expr::Not(inner) if matches!(*inner, Expr::Compare(..))));
        assert_eq!(parse("plan>=Standard").unwrap().canonical(), "plan >= Standard");
        assert_eq!(parse("x in [Courier,Pickup]").unwrap().canonical(), "x in [Courier, Pickup]");
        assert_eq!(parse("(a or x in [Pickup]) and Premium").unwrap().constants(), ["Pickup", "Premium"]);
    }

    #[test]
    fn test_parse_errors_explain_in_both_languages() {
        let cases = [
            ("", "puste", "empty"),
            ("plan = Premium", "„==”", "“==”"),
            ("a && b", "„and”", "“and”"),
            ("a || b", "„or”", "“or”"),
            ("!a", "„not”", "“not”"),
            ("plan ≥ Premium", "„>=”", "“>=”"),
            ("przesyłka", "diakrytycznych", "diacritics"),
            ("Basic < plan < Premium", "łańcuch", "chain"),
            ("a AND b", "małymi literami", "lower case"),
            ("a i b", "„and”", "“and”"),
            ("x in [Courier, plan]", "nie jest stałą", "is not a constant"),
            ("x in Courier", "listy", "a list"),
            ("x not y", "oczekiwano „in”", "“in” was expected"),
            ("(a or b", "„)”", "“)”"),
            ("plan == 4", "liczb", "numbers"),
            ("plan == \"Premium\"", "cudzysłowu", "quotation"),
            ("a and", "niepełne", "incomplete"),
            ("[Courier]", "tylko po", "only after"),
        ];
        for (src, pl, en) in cases {
            let err = with_lang(Lang::Pl, || parse(src).unwrap_err());
            assert!(err.message.contains(pl), "{src:?} -> {err:?}");
            let err = with_lang(Lang::En, || parse(src).unwrap_err());
            assert!(err.message.contains(en), "{src:?} -> {err:?}");
        }
        assert_eq!(parse("a = b").unwrap_err().column, 3);
        with_lang(Lang::Pl, || assert_eq!(parse("a = b").unwrap_err().to_string(), "kolumna 3: pojedynczy znak „=”; porównanie zapisuje się „==”"));
        with_lang(Lang::En, || assert_eq!(parse("a = b").unwrap_err().to_string(), "column 3: a single “=”; a comparison is written “==”"));
    }

    #[test]
    fn test_humanize_in_both_languages() {
        let label = |n: &str| (n == "plan").then(|| "Plan".to_string());
        with_lang(Lang::Pl, || {
            assert_eq!(parse("plan >= Standard").unwrap().humanize(&label), "Plan ≥ Standard");
            assert_eq!(parse("express and not gift").unwrap().humanize(&label), "express i nie gift");
            assert_eq!(parse("a or b").unwrap().humanize(&label), "a lub b");
            assert_eq!(parse("plan == Premium").unwrap().humanize(&label), "Plan = Premium");
            assert_eq!(parse("plan != Premium").unwrap().humanize(&label), "Plan ≠ Premium");
            assert_eq!(parse("plan <= Standard").unwrap().humanize(&label), "Plan ≤ Standard");
            assert_eq!(parse("x in [Courier, Pickup]").unwrap().humanize(&label), "x w {Courier, Pickup}");
            assert_eq!(parse("x not in [Pickup]").unwrap().humanize(&label), "x nie w {Pickup}");
            assert_eq!(parse("(a or b) and True").unwrap().humanize(&label), "(a lub b) i prawda");
        });
        with_lang(Lang::En, || {
            assert_eq!(parse("express and not gift").unwrap().humanize(&label), "express and not gift");
            assert_eq!(parse("x not in [Pickup]").unwrap().humanize(&label), "x not in {Pickup}");
            assert_eq!(parse("(a or b) and False").unwrap().humanize(&label), "(a or b) and false");
            assert_eq!(parse("plan >= Standard").unwrap().humanize(&label), "Plan ≥ Standard");
        });
    }

    #[test]
    fn test_eval_semantics() {
        let f = facts(&[
            ("plan", t("Standard")),
            ("express", Value::Bool(true)),
            ("insured", Value::Bool(false)),
            ("note", t("")),
            ("delivery", t("Courier")),
        ]);
        let l = levels();
        let ev = |s: &str| parse(s).unwrap().eval(&f, &l);
        assert_eq!(ev("plan >= Standard"), Ok(true));
        assert_eq!(ev("plan >= Premium"), Ok(false));
        assert_eq!(ev("plan < Premium"), Ok(true));
        assert_eq!(ev("plan == Standard"), Ok(true));
        assert_eq!(ev("plan != Standard"), Ok(false));
        assert_eq!(ev("express and not insured"), Ok(true));
        assert_eq!(ev("insured or note"), Ok(false)); // empty text is false
        assert_eq!(ev("delivery"), Ok(true)); // non-empty text is true
        assert_eq!(ev("delivery in [Courier, Pickup]"), Ok(true));
        assert_eq!(ev("delivery not in [Courier]"), Ok(false));
        assert_eq!(ev("express in [Courier]"), Ok(false)); // a logical value is never in a list
        assert_eq!(ev("express == Basic"), Ok(false)); // equality never errors
        assert_eq!(ev("(express or insured) and plan == Standard"), Ok(true));
        assert_eq!(ev("True and not False"), Ok(true));
        // Level order is the listed order, not string order ("Basic" < "Premium" < "Standard").
        assert_eq!(ev("plan > Basic"), Ok(true));
        assert_eq!(ev("Premium > Standard"), Ok(true));
    }

    #[test]
    fn test_eval_errors() {
        let f = facts(&[("plan", t("Standard")), ("delivery", t("Pickup")), ("express", Value::Bool(true))]);
        let l = levels();
        assert_eq!(parse("missing or express").unwrap().eval(&f, &l), Err(EvalError::MissingFact("missing".into())));
        // No short-circuit: the missing fact is reported even after a true operand.
        assert_eq!(parse("express or missing").unwrap().eval(&f, &l), Err(EvalError::MissingFact("missing".into())));
        assert_eq!(
            parse("delivery >= Courier").unwrap().eval(&f, &l),
            Err(EvalError::Ordering("Pickup".into(), "Courier".into()))
        );
        assert_eq!(parse("express > Basic").unwrap().eval(&f, &l), Err(EvalError::Ordering("True".into(), "Basic".into())));
        // Without levels nothing is ordered.
        assert_eq!(parse("plan > Basic").unwrap().eval(&f, &[]), Err(EvalError::Ordering("Standard".into(), "Basic".into())));
        let d = EvalError::MissingFact("x".into()).diagnostic(4, "x", &l);
        assert_eq!((d.code, d.line), ("IMD-503", 4));
        with_lang(Lang::Pl, || {
            assert_eq!(
                EvalError::Ordering("a".into(), "b".into()).diagnostic(1, "a > b", &l).message,
                "wyrażenie „a > b” porównuje kolejność wartości „a” i „b”; kolejność jest określona tylko między poziomami: Basic, Standard, Premium"
            );
        });
        with_lang(Lang::En, || {
            assert_eq!(
                EvalError::Ordering("a".into(), "b".into()).diagnostic(1, "a > b", &[]).message,
                "expression “a > b” compares the order of the values “a” and “b”; no levels are defined in itamd.json"
            );
        });
    }

    fn vocab() -> Vocabulary {
        Vocabulary::parse(
            r#"{"standard": "ITA-MD 1.2", "facts": {
                "plan": {"type": "level", "label": "Plan"},
                "express": {"type": "boolean"},
                "delivery": {"type": "enum", "values": ["Courier", "Pickup"]}
            }}"#,
        )
        .unwrap()
    }

    fn codes(src: &str, v: Option<&Vocabulary>, s: Option<&Settings>) -> Vec<&'static str> {
        let mut out = Vec::new();
        check(&parse(src).unwrap(), v, s, 1, &mut out);
        out.iter().map(|d| d.code).collect()
    }

    #[test]
    fn test_static_checks_with_vocabulary_and_settings() {
        let (v, s) = (vocab(), settings());
        let (v, s) = (Some(&v), Some(&s));
        assert!(codes("plan >= Standard and express", v, s).is_empty());
        assert_eq!(codes("gift_wrap", v, s), ["IMD-402"]);
        assert_eq!(codes("delivery >= Pickup", v, s), ["IMD-403"]); // one per comparison
        assert_eq!(codes("express > Basic", v, s), ["IMD-403"]);
        assert_eq!(codes("plan > Courier", v, s), ["IMD-403"]);
        assert_eq!(codes("delivery == Basic", v, s), ["IMD-405"]);
        assert_eq!(codes("delivery in [Courier, Basic]", v, s), ["IMD-405"]);
        assert_eq!(codes("express == Basic", v, s), ["IMD-405"]);
        assert_eq!(codes("plan == Express", v, s), ["IMD-405"]);
        assert!(codes("plan in [Standard, Premium]", v, s).is_empty());
        // Known constants: settings constants, levels, vocabulary enum values.
        assert_eq!(codes("delivery == Drone", v, s), ["IMD-404", "IMD-405"]);
        assert_eq!(codes("Gold", v, s), ["IMD-404"]);
    }

    #[test]
    fn test_static_checks_without_vocabulary_or_settings() {
        assert!(codes("anything and other", None, None).is_empty());
        // No known constants: nothing resembles one "out of range".
        assert!(codes("plan == Gold", None, None).is_empty());
        // No levels: every order comparison is an error.
        assert_eq!(codes("x >= Standard", None, None), ["IMD-403"]);
        let s = settings();
        assert!(codes("x >= Standard", None, Some(&s)).is_empty());
        assert_eq!(codes("x >= Courier", None, Some(&s)), ["IMD-404", "IMD-403"]);
        assert_eq!(codes("plan == Gold", None, Some(&s)), ["IMD-404"]);
        with_lang(Lang::Pl, || {
            let mut out = Vec::new();
            check(&parse("x >= Standard").unwrap(), None, None, 1, &mut out);
            assert_eq!(out[0].message, "„x >= Standard”: poziomy nie są zdefiniowane w itamd.json; porównania <, <=, >, >= wymagają poziomów");
        });
    }
}
