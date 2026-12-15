//! Settings of a project's ITA-MD documents: the `itamd.json` file placed in
//! the sources' folder or any folder above it (found like the vocabulary).
//!
//! Everything that depends on the documents' domain lives here, never in
//! code: the stub wordings, the ordered levels (and the fact that holds a
//! configuration's level), and the constants an expression may name. Every
//! key is optional and has a Polish and an English spelling:
//!
//! ```json
//! {
//!   "standard": "ITA-MD 1.2",
//!   "stubs": { "block": "Not applicable.", "cell": "not applicable" },
//!   "levels": { "fact": "plan", "values": ["Basic", "Standard", "Premium"] },
//!   "constants": ["Express", "Courier"]
//! }
//! ```
//!
//! Without settings the stubs are neutral and in the language of the
//! directive that leaves them, and there are no levels (order comparisons
//! and level-column tables are errors).

use std::path::{Path, PathBuf};

use super::diag::Diagnostic;
use super::expr::is_constant;
use super::vocab::{check_standard, field, is_fact_name, unknown_keys};
use crate::i18n::Lang;
use crate::json::{self, Json};
use crate::t;

/// The file name of a project's ITA-MD settings.
pub const SETTINGS_FILE: &str = "itamd.json";

const ROOT_KEYS: [(&str, &str); 4] = [("standard", "standard"), ("zaślepki", "stubs"), ("poziomy", "levels"), ("stałe", "constants")];
const STUB_KEYS: [(&str, &str); 2] = [("blok", "block"), ("komórka", "cell")];
const LEVEL_KEYS: [(&str, &str); 2] = [("fakt", "fact"), ("wartości", "values")];

/// A project's ITA-MD settings. `Settings::default()` is "no settings file".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// The standard version the file declares, when it declares one.
    pub standard: Option<String>,
    /// The stub sentence of a block that does not apply (both languages).
    pub stub_block: Option<String>,
    /// The stub of a table cell left by a row that does not apply.
    pub stub_cell: Option<String>,
    /// The fact that holds a configuration's level (`TABLE · columns: level`).
    pub level_fact: Option<String>,
    /// The levels, lowest first (empty: no levels defined).
    pub levels: Vec<String>,
    /// Further constants expressions may name.
    pub constants: Vec<String>,
    /// The file it was loaded from, when loaded from disk.
    pub path: Option<PathBuf>,
}

/// No settings at all.
pub(crate) static NO_SETTINGS: Settings = Settings {
    standard: None,
    stub_block: None,
    stub_cell: None,
    level_fact: None,
    levels: Vec::new(),
    constants: Vec::new(),
    path: None,
};

/// The default stub sentence of a block, in the directive's language.
pub fn default_stub_block(lang: Lang) -> &'static str {
    match lang {
        Lang::Pl => "Nie dotyczy.",
        Lang::En => "Not applicable.",
    }
}

/// The default stub of a table cell, in the directive's language.
pub fn default_stub_cell(lang: Lang) -> &'static str {
    match lang {
        Lang::Pl => "nie dotyczy",
        Lang::En => "not applicable",
    }
}

impl Settings {
    /// `settings`, or "no settings" for `None`.
    pub(crate) fn or_none(settings: Option<&Settings>) -> &Settings {
        settings.unwrap_or(&NO_SETTINGS)
    }

    /// Parse a settings file's text. Every problem is IMD-507 (a file for
    /// another major version of the standard included).
    pub fn parse(text: &str) -> Result<Settings, Vec<Diagnostic>> {
        let bad = |msg: String| vec![Diagnostic::new("IMD-507", 0, msg)];
        let root = json::parse(text).map_err(|e| bad(t!("niepoprawny JSON ({e})", "invalid JSON ({e})")))?;
        if root.as_object().is_none() {
            return Err(bad(t!("plik ustawień musi zawierać obiekt JSON", "a settings file must hold a JSON object")));
        }
        let mut errors = Vec::new();
        let strict = match root.get("standard") {
            None => true,
            Some(_) => check_standard(&root, "IMD-507", "IMD-507", false)?,
        };
        if strict {
            unknown_keys(&root, &ROOT_KEYS, "", &mut errors);
        }
        let mut settings = Settings { standard: root.get("standard").and_then(Json::as_str).map(str::to_string), ..Settings::default() };
        if let Some(stubs) = field(&root, ROOT_KEYS[1], &mut errors) {
            match stubs.as_object() {
                None => errors.push(t!("„stubs” musi być obiektem", "“stubs” must be an object")),
                Some(_) => {
                    if strict {
                        unknown_keys(stubs, &STUB_KEYS, "stubs: ", &mut errors);
                    }
                    settings.stub_block = text_field(stubs, STUB_KEYS[0], &mut errors);
                    settings.stub_cell = text_field(stubs, STUB_KEYS[1], &mut errors);
                }
            }
        }
        if let Some(levels) = field(&root, ROOT_KEYS[2], &mut errors) {
            match levels.as_object() {
                None => errors.push(t!("„levels” musi być obiektem", "“levels” must be an object")),
                Some(_) => {
                    if strict {
                        unknown_keys(levels, &LEVEL_KEYS, "levels: ", &mut errors);
                    }
                    let fact = text_field(levels, LEVEL_KEYS[0], &mut errors);
                    let values = constant_list(levels, LEVEL_KEYS[1], &mut errors);
                    match (fact, values) {
                        (Some(fact), Some(values)) if !values.is_empty() => {
                            if !is_fact_name(&fact) {
                                errors.push(t!(
                                    "„levels.fact”: „{fact}” nie jest nazwą faktu (mała litera albo „_” na początku, litery łacińskie bez znaków diakrytycznych, cyfry, „_”)",
                                    "“levels.fact”: “{fact}” is not a fact name (a lower-case letter or “_” first, then Latin letters without diacritics, digits, “_”)"
                                ));
                            }
                            settings.level_fact = Some(fact);
                            settings.levels = values;
                        }
                        _ => errors.push(t!(
                            "„levels” wymaga faktu („fact”) i niepustej listy wartości („values”)",
                            "“levels” needs a fact (“fact”) and a non-empty list of values (“values”)"
                        )),
                    }
                }
            }
        }
        if let Some(constants) = constant_list(&root, ROOT_KEYS[3], &mut errors) {
            settings.constants = constants;
        }
        let mut seen: Vec<&str> = Vec::new();
        for level in &settings.levels {
            if seen.contains(&level.as_str()) {
                errors.push(t!("poziom „{level}” podany więcej niż raz", "level “{level}” is given more than once"));
            }
            seen.push(level);
        }
        if errors.is_empty() {
            Ok(settings)
        } else {
            Err(errors.into_iter().map(|m| Diagnostic::new("IMD-507", 0, m)).collect())
        }
    }

    /// Load a settings file from disk.
    pub fn load(path: &Path) -> Result<Settings, Vec<Diagnostic>> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            let shown = path.display();
            vec![Diagnostic::new("IMD-507", 0, t!("nie można odczytać {shown}: {e}", "cannot read {shown}: {e}"))]
        })?;
        let mut s = Settings::parse(&text).map_err(|diags| {
            diags
                .into_iter()
                .map(|mut d| {
                    d.message = format!("{}: {}", path.display(), d.message);
                    d
                })
                .collect::<Vec<_>>()
        })?;
        s.path = Some(path.to_path_buf());
        Ok(s)
    }

    /// The settings file that applies to documents in `dir`: the first
    /// `itamd.json` found in `dir` or a folder above it.
    pub fn discover(dir: &Path) -> Option<PathBuf> {
        dir.ancestors().map(|d| d.join(SETTINGS_FILE)).find(|p| p.is_file())
    }

    /// The stub sentence of a block left by a directive in `lang`.
    pub fn stub_block(&self, lang: Lang) -> &str {
        self.stub_block.as_deref().unwrap_or_else(|| default_stub_block(lang))
    }

    /// The stub of a table cell left by a row directive in `lang`.
    pub fn stub_cell(&self, lang: Lang) -> &str {
        self.stub_cell.as_deref().unwrap_or_else(|| default_stub_cell(lang))
    }

    /// Every stub wording a compiled text of these settings may hold:
    /// `(block stubs, cell stubs)`, without repetitions.
    pub fn stub_wordings(&self) -> (Vec<&str>, Vec<&str>) {
        let mut blocks = vec![self.stub_block(Lang::Pl), self.stub_block(Lang::En)];
        let mut cells = vec![self.stub_cell(Lang::Pl), self.stub_cell(Lang::En)];
        blocks.dedup();
        cells.dedup();
        (blocks, cells)
    }

    /// True when levels are defined.
    pub fn has_levels(&self) -> bool {
        !self.levels.is_empty()
    }

    /// The position of `value` among the levels (0 = lowest).
    pub fn rank(&self, value: &str) -> Option<usize> {
        self.levels.iter().position(|l| l == value)
    }
}

/// A text member (`pl` or `en` key).
fn text_field(obj: &Json, key: (&str, &str), errors: &mut Vec<String>) -> Option<String> {
    match field(obj, key, errors)? {
        Json::String(s) => Some(s.clone()),
        other => {
            let (name, kind) = (key.1, other.type_name());
            errors.push(t!("„{name}” musi być tekstem, jest {kind}", "“{name}” must be a text, it is {kind}"));
            None
        }
    }
}

/// A list of constants (`pl` or `en` key).
fn constant_list(obj: &Json, key: (&str, &str), errors: &mut Vec<String>) -> Option<Vec<String>> {
    let value = field(obj, key, errors)?;
    let name = key.1;
    let Json::Array(items) = value else {
        errors.push(t!("„{name}” musi być listą stałych", "“{name}” must be a list of constants"));
        return None;
    };
    let mut out = Vec::new();
    for item in items {
        match item.as_str() {
            Some(s) if is_constant(s) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => out.push(s.to_string()),
            _ => {
                let shown = match item {
                    Json::String(s) => format!("\"{s}\""),
                    other => other.type_name().to_string(),
                };
                errors.push(t!(
                    "„{name}”: {shown} nie jest stałą (wielka litera na początku, litery łacińskie bez znaków diakrytycznych, cyfry, „_”)",
                    "“{name}”: {shown} is not a constant (a capital letter first, then Latin letters without diacritics, digits, “_”)"
                ));
            }
        }
    }
    Some(out)
}

/// The settings that apply to documents in `dir` (see
/// [`Settings::discover`]): `(None, [])` when there is no file, `(None,
/// diagnostics)` when the file exists but cannot be used.
pub fn settings_for(dir: &Path) -> (Option<Settings>, Vec<Diagnostic>) {
    match Settings::discover(dir) {
        None => (None, Vec::new()),
        Some(path) => match Settings::load(&path) {
            Ok(s) => (Some(s), Vec::new()),
            Err(diags) => (None, diags),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::with_lang;

    const GOOD: &str = r#"{
        "standard": "ITA-MD 1.2",
        "stubs": { "block": "Not offered.", "cell": "not offered" },
        "levels": { "fact": "plan", "values": ["Basic", "Standard", "Premium"] },
        "constants": ["Express", "Courier"]
    }"#;

    fn codes(r: Result<Settings, Vec<Diagnostic>>) -> Vec<&'static str> {
        r.err().unwrap().iter().map(|d| d.code).collect()
    }

    #[test]
    fn test_parse_english_and_polish_keys() {
        let s = Settings::parse(GOOD).unwrap();
        assert_eq!(s.level_fact.as_deref(), Some("plan"));
        assert_eq!(s.levels, ["Basic", "Standard", "Premium"]);
        assert_eq!(s.constants, ["Express", "Courier"]);
        assert_eq!((s.stub_block(Lang::Pl), s.stub_cell(Lang::En)), ("Not offered.", "not offered"));
        assert_eq!(s.rank("Premium"), Some(2));
        assert!(s.has_levels());
        let pl = Settings::parse(
            r#"{"standard": "ITA-MD 1.2", "zaślepki": {"blok": "Nie oferujemy.", "komórka": "nie oferujemy"},
                "poziomy": {"fakt": "plan", "wartości": ["Basic", "Standard", "Premium"]}, "stałe": ["Express", "Courier"]}"#,
        )
        .unwrap();
        assert_eq!((pl.levels.clone(), pl.constants.clone(), pl.level_fact.clone()), (s.levels.clone(), s.constants.clone(), s.level_fact.clone()));
        assert_eq!(pl.stub_block(Lang::En), "Nie oferujemy.");
        // Every key is optional; older minor versions are accepted.
        assert_eq!(Settings::parse("{}").unwrap(), Settings::default());
        for v in ["1.0", "1.1", "1.2"] {
            assert!(Settings::parse(&format!(r#"{{"standard": "ITA-MD {v}"}}"#)).is_ok(), "{v}");
        }
    }

    #[test]
    fn test_default_stubs_follow_the_directive_language() {
        let none = Settings::default();
        assert_eq!((none.stub_block(Lang::Pl), none.stub_cell(Lang::Pl)), ("Nie dotyczy.", "nie dotyczy"));
        assert_eq!((none.stub_block(Lang::En), none.stub_cell(Lang::En)), ("Not applicable.", "not applicable"));
        assert_eq!(none.stub_wordings(), (vec!["Nie dotyczy.", "Not applicable."], vec!["nie dotyczy", "not applicable"]));
        let only_block = Settings::parse(r#"{"stubs": {"block": "Skipped."}}"#).unwrap();
        assert_eq!(only_block.stub_wordings(), (vec!["Skipped."], vec!["nie dotyczy", "not applicable"]));
        assert!(!none.has_levels());
    }

    #[test]
    fn test_settings_errors_are_imd_507() {
        for bad in [
            "{",
            "[]",
            r#"{"standard": "ITA-MD 2.0"}"#,
            r#"{"standard": "2.0"}"#,
            r#"{"stubs": "x"}"#,
            r#"{"stubs": {"block": 1}}"#,
            r#"{"levels": {"values": ["Basic"]}}"#,
            r#"{"levels": {"fact": "plan", "values": []}}"#,
            r#"{"levels": {"fact": "Plan", "values": ["Basic"]}}"#,
            r#"{"levels": {"fact": "plan", "values": ["basic"]}}"#,
            r#"{"levels": {"fact": "plan", "values": ["Basic", "Basic"]}}"#,
            r#"{"constants": ["courier"]}"#,
            r#"{"constants": "Courier"}"#,
            r#"{"colours": []}"#,
            r#"{"stubs": {"row": "x"}}"#,
            r#"{"stubs": {"block": "x"}, "zaślepki": {"blok": "y"}}"#,
        ] {
            assert_eq!(codes(Settings::parse(bad)).first(), Some(&"IMD-507"), "{bad}");
        }
        // A newer minor version may add keys; they are ignored.
        assert!(Settings::parse(r#"{"standard": "ITA-MD 1.9", "colours": []}"#).is_ok());
        with_lang(Lang::En, || {
            let e = Settings::parse(r#"{"constants": ["courier"]}"#).unwrap_err();
            assert_eq!(e[0].message, "“constants”: \"courier\" is not a constant (a capital letter first, then Latin letters without diacritics, digits, “_”)");
        });
        with_lang(Lang::Pl, || {
            let e = Settings::parse(r#"{"levels": {"fact": "plan"}}"#).unwrap_err();
            assert_eq!(e[0].message, "„levels” wymaga faktu („fact”) i niepustej listy wartości („values”)");
        });
    }

    #[test]
    fn test_discover_and_settings_for() {
        let root = std::env::temp_dir().join(format!("mdfiles_itamd_settings_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let deep = root.join("a").join("b");
        std::fs::create_dir_all(&deep).unwrap();
        assert!(matches!(settings_for(&deep), (None, d) if d.is_empty()));
        std::fs::write(root.join(SETTINGS_FILE), "{ broken").unwrap();
        let (s, d) = settings_for(&deep);
        assert!(s.is_none() && d[0].code == "IMD-507");
        std::fs::write(root.join(SETTINGS_FILE), GOOD).unwrap();
        assert_eq!(Settings::discover(&deep), Some(root.join(SETTINGS_FILE)));
        let (s, d) = settings_for(&deep);
        assert!(d.is_empty());
        assert_eq!(s.unwrap().path, Some(root.join(SETTINGS_FILE)));
        let _ = std::fs::remove_dir_all(&root);
    }
}
