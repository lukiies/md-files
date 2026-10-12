//! The ITA-MD error catalogue: every problem a tool can report has a stable
//! code (`IMD-nnn`), a severity, and a one-line title in Polish and in
//! English. The handbooks' error chapters document exactly this table (a
//! test keeps them in sync).

use std::fmt;

use crate::i18n::{self, Lang};

/// How serious a diagnostic is. Errors make a source non-conforming and stop
/// a compiler; warnings point at style or likely mistakes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    /// The word used in reports, in the user-interface language.
    pub fn label(self) -> &'static str {
        self.label_in(i18n::lang())
    }

    /// The word used in reports, in `lang`.
    pub fn label_in(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Severity::Error, Lang::Pl) => "błąd",
            (Severity::Warning, Lang::Pl) => "ostrzeżenie",
            (Severity::Error, Lang::En) => "error",
            (Severity::Warning, Lang::En) => "warning",
        }
    }
}

/// One entry of the error catalogue.
pub struct CatalogueEntry {
    pub code: &'static str,
    pub severity: Severity,
    /// The Polish title.
    pub title: &'static str,
    /// The English title.
    pub title_en: &'static str,
}

impl CatalogueEntry {
    /// The title in `lang`.
    pub fn title_in(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Pl => self.title,
            Lang::En => self.title_en,
        }
    }

    /// The title in the user-interface language.
    pub fn localized_title(&self) -> &'static str {
        self.title_in(i18n::lang())
    }
}

const fn e(code: &'static str, title: &'static str, title_en: &'static str) -> CatalogueEntry {
    CatalogueEntry { code, severity: Severity::Error, title, title_en }
}

const fn w(code: &'static str, title: &'static str, title_en: &'static str) -> CatalogueEntry {
    CatalogueEntry { code, severity: Severity::Warning, title, title_en }
}

/// The complete error catalogue of the standard, in code order.
pub const CATALOGUE: &[CatalogueEntry] = &[
    // 0xx: lexical form of a directive
    e("IMD-001", "Niezamknięta dyrektywa: brak nawiasu zamykającego w tej samej linii", "Unclosed directive: no closing bracket on the same line"),
    e("IMD-002", "Nieznane słowo kluczowe po nawiasie otwierającym", "Unknown keyword after the opening bracket"),
    e("IMD-003", "Samotny nawias zamykający", "Stray closing bracket"),
    e("IMD-004", "Nieprawidłowa linia dyrektywy blokowej", "Invalid block directive line"),
    w("IMD-005", "Niekanoniczny zapis dyrektywy", "Non-canonical spelling of a directive"),
    e("IMD-006", "Nieznana opcja", "Unknown option"),
    e("IMD-007", "Nieznana wartość opcji", "Unknown option value"),
    e("IMD-008", "Opcja niedozwolona w tym miejscu", "Option not allowed here"),
    e("IMD-009", "Powtórzona opcja", "Repeated option"),
    e("IMD-010", "Brak wyrażenia", "Missing expression"),
    e("IMD-011", "Zbędne wyrażenie", "Superfluous expression"),
    // 1xx: block directives
    e("IMD-101", "JEŻELI bez KONIEC (blok)", "IF without END (block)"),
    e("IMD-102", "KONIEC bez JEŻELI (blok)", "END without IF (block)"),
    e("IMD-103", "ALBO JEŻELI albo W PRZECIWNYM RAZIE poza blokiem", "ELSE IF or ELSE outside a block"),
    e("IMD-104", "Gałąź po W PRZECIWNYM RAZIE (blok)", "Branch after ELSE (block)"),
    e("IMD-105", "Brak pustej linii po dyrektywie blokowej", "No blank line after a block directive"),
    w("IMD-106", "Różne wcięcie linii jednego bloku", "Different indentation of the lines of one block"),
    // 2xx: inline directives
    e("IMD-201", "JEŻELI w linii bez KONIEC w tej samej linii", "Inline IF without END on the same line"),
    e("IMD-202", "KONIEC w linii bez JEŻELI", "Inline END without IF"),
    e("IMD-203", "ALBO JEŻELI albo W PRZECIWNYM RAZIE w linii bez JEŻELI", "Inline ELSE IF or ELSE without IF"),
    e("IMD-204", "Gałąź po W PRZECIWNYM RAZIE (w linii)", "Branch after ELSE (inline)"),
    e("IMD-205", "Dyrektywa w linii przekracza granicę komórki tabeli", "Inline directive crosses a table cell boundary"),
    // 3xx: rows and tables
    e("IMD-301", "WIERSZ poza początkiem pierwszej komórki wiersza tabeli", "ROW not at the start of the first cell of a table row"),
    e("IMD-302", "Więcej niż jedna dyrektywa WIERSZ w wierszu", "More than one ROW directive in a row"),
    e("IMD-303", "TABELA poza linią blokową", "TABLE outside a block line"),
    e("IMD-304", "Po dyrektywie TABELA nie następuje tabela", "No table after a TABLE directive"),
    e("IMD-305", "TABELA bez opcji „kolumny: poziom”", "TABLE without the option “columns: level”"),
    e("IMD-306", "WIERSZ w linii blokowej", "ROW on a block line"),
    w("IMD-307", "Tabela pod dyrektywą TABELA nie ma kolumn Poziomów", "The table under a TABLE directive has no level columns"),
    e("IMD-308", "TABELA bez zdefiniowanych poziomów", "TABLE without defined levels"),
    // 4xx: expressions
    e("IMD-401", "Błąd składni wyrażenia", "Expression syntax error"),
    e("IMD-402", "Identyfikator spoza słownika faktów", "Identifier outside the fact vocabulary"),
    e("IMD-403", "Porównanie kolejności poza Poziomami", "Order comparison outside levels"),
    w("IMD-404", "Identyfikator przypomina stałą spoza zakresu", "Identifier resembles a constant outside the range"),
    e("IMD-405", "Wartość spoza dziedziny faktu", "Value outside the domain of the fact"),
    // 5xx: vocabulary, fact sets and settings
    e("IMD-501", "Nieprawidłowy plik słownika faktów", "Invalid fact vocabulary file"),
    e("IMD-502", "Słownik dla innej wersji głównej standardu", "Vocabulary for another major version of the standard"),
    e("IMD-503", "Brak faktu w zestawie faktów", "Fact missing from the fact set"),
    e("IMD-504", "Fakt spoza słownika w zestawie faktów", "Fact outside the vocabulary in the fact set"),
    e("IMD-505", "Wartość faktu niezgodna z typem", "Fact value does not match its type"),
    e("IMD-506", "Nieprawidłowy plik faktów", "Invalid fact set file"),
    e("IMD-507", "Nieprawidłowy plik ustawień", "Invalid settings file"),
    // 6xx: compilation units and results
    e("IMD-601", "Blok z zaślepką obejmuje więcej niż jedną jednostkę", "A stubbed block covers more than one unit"),
    e("IMD-602", "Blok z zaślepką bez oznaczenia jednostki", "A stubbed block without a unit designation"),
    e("IMD-603", "Pozostałość dyrektywy po kompilacji", "Directive left over after compilation"),
    e("IMD-604", "Porównanie kolejności wartości niebędących Poziomami", "Order comparison of values that are not levels"),
    // 7xx: migration
    e("IMD-701", "Pozostałość znacznika prowizorycznego w komentarzu HTML", "Leftover provisional marker in an HTML comment"),
    // 8xx: anchors and links
    e("IMD-801", "Powtórzona kotwica", "Repeated anchor"),
];

/// The catalogue entry for `code`. Panics on an unknown code: codes are
/// compile-time constants of this crate, so a miss is a programming error.
pub fn entry(code: &str) -> &'static CatalogueEntry {
    CATALOGUE
        .iter()
        .find(|e| e.code == code)
        .unwrap_or_else(|| panic!("unknown ITA-MD code {code}"))
}

/// A problem found in a source, a vocabulary, a settings file, or a fact
/// set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Catalogue code, e.g. `IMD-101`.
    pub code: &'static str,
    pub severity: Severity,
    /// 1-based source line; 0 when the problem concerns a whole file.
    pub line: usize,
    /// Explanation of this occurrence, in the user-interface language at the
    /// time it was found.
    pub message: String,
}

impl Diagnostic {
    /// A diagnostic with the catalogue severity of `code`.
    pub fn new(code: &'static str, line: usize, message: impl Into<String>) -> Diagnostic {
        let entry = entry(code);
        Diagnostic { code: entry.code, severity: entry.severity, line, message: message.into() }
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lang = i18n::lang();
        if self.line > 0 {
            let word = match lang {
                Lang::Pl => "linia",
                Lang::En => "line",
            };
            write!(f, "{word} {}: ", self.line)?;
        }
        write!(f, "{} ({}): {}", self.code, self.severity.label_in(lang), self.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::with_lang;

    #[test]
    fn test_catalogue_codes_are_unique_and_sorted() {
        let codes: Vec<&str> = CATALOGUE.iter().map(|e| e.code).collect();
        let mut sorted = codes.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(codes, sorted);
        for c in codes {
            assert!(c.starts_with("IMD-") && c.len() == 7, "{c}");
        }
        for e in CATALOGUE {
            assert!(!e.title.is_empty() && !e.title_en.is_empty(), "{}", e.code);
        }
    }

    #[test]
    fn test_diagnostic_takes_catalogue_severity_and_formats_in_both_languages() {
        let d = Diagnostic::new("IMD-005", 7, "podwójna spacja");
        assert_eq!(d.severity, Severity::Warning);
        assert!(!d.is_error());
        let f = Diagnostic::new("IMD-501", 0, "zły JSON");
        with_lang(Lang::Pl, || {
            assert_eq!(d.to_string(), "linia 7: IMD-005 (ostrzeżenie): podwójna spacja");
            assert_eq!(f.to_string(), "IMD-501 (błąd): zły JSON");
            assert_eq!(entry("IMD-801").localized_title(), "Powtórzona kotwica");
        });
        with_lang(Lang::En, || {
            assert_eq!(d.to_string(), "line 7: IMD-005 (warning): podwójna spacja");
            assert_eq!(f.to_string(), "IMD-501 (error): zły JSON");
            assert_eq!(entry("IMD-801").localized_title(), "Repeated anchor");
        });
    }

    #[test]
    #[should_panic(expected = "unknown ITA-MD code")]
    fn test_unknown_code_panics() {
        let _ = entry("IMD-999");
    }
}
