//! Fact vocabularies and fact sets.
//!
//! The facts a directive may read are a closed set owned by the project that
//! writes the sources. A project declares its vocabulary in an
//! `itamd-vocabulary.json` (or Polish `itamd-slownik.json`) file placed in
//! the sources' folder or any folder above it; tools find it by walking up
//! from the document. Every key has a Polish and an English spelling. A fact
//! set (the facts of one configuration, used by a compiler) is a JSON object
//! of fact values.

use std::path::{Path, PathBuf};

use super::diag::Diagnostic;
use super::expr::{is_constant, Facts, Value};
use super::settings::Settings;
use crate::i18n::{self, Lang};
use crate::json::{self, Json};
use crate::t;

/// The Polish file name a project's vocabulary is declared under.
pub const VOCABULARY_FILE: &str = "itamd-slownik.json";
/// Both file names of a vocabulary, the Polish one first (it wins when a
/// folder holds both).
pub const VOCABULARY_FILES: [&str; 2] = [VOCABULARY_FILE, "itamd-vocabulary.json"];

const ROOT_KEYS: [(&str, &str); 4] = [("standard", "standard"), ("nazwa", "name"), ("opis", "description"), ("fakty", "facts")];
const FACT_KEYS: [(&str, &str); 4] = [("typ", "type"), ("etykieta", "label"), ("opis", "description"), ("wartości", "values")];

/// The type of a fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactType {
    /// `logiczny` / `boolean`: true or false.
    Logical,
    /// `poziom` / `level`: one of the levels of the settings (the only
    /// ordered type).
    Level,
    /// `wyliczeniowy` / `enum`: one of the listed constants, or empty (not
    /// set).
    Enum(Vec<String>),
}

impl FactType {
    /// The type's name in `lang`.
    pub fn word_in(&self, lang: Lang) -> &'static str {
        match (self, lang) {
            (FactType::Logical, Lang::Pl) => "logiczny",
            (FactType::Level, Lang::Pl) => "poziom",
            (FactType::Enum(_), Lang::Pl) => "wyliczeniowy",
            (FactType::Logical, Lang::En) => "boolean",
            (FactType::Level, Lang::En) => "level",
            (FactType::Enum(_), Lang::En) => "enum",
        }
    }
}

/// One fact of a vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactDef {
    pub name: String,
    pub kind: FactType,
    /// Short reader-facing name shown by viewers instead of the identifier.
    pub label: Option<String>,
    /// What the fact means and where its value comes from.
    pub description: Option<String>,
}

/// A project's fact vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vocabulary {
    /// The standard version the vocabulary declares, e.g. `ITA-MD 1.2`.
    pub standard: String,
    /// Optional vocabulary name (`nazwa` / `name`).
    pub name: Option<String>,
    pub facts: Vec<FactDef>,
    /// The file it was loaded from, when loaded from disk.
    pub path: Option<PathBuf>,
}

/// Split `ITA-MD MAJOR.MINOR` into its numbers.
fn parse_version(s: &str) -> Option<(u32, u32)> {
    let rest = s.strip_prefix("ITA-MD ")?;
    let (major, minor) = rest.split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Check the `standard` member of a vocabulary or settings file: malformed
/// or missing is `bad_code`, another major version `major_code`. Returns
/// whether unknown keys are errors (this or an older minor version: a
/// newer minor version may add keys this implementation ignores).
pub(crate) fn check_standard(
    root: &Json,
    bad_code: &'static str,
    major_code: &'static str,
    vocabulary: bool,
) -> Result<bool, Vec<Diagnostic>> {
    let bad = |msg: String| vec![Diagnostic::new(bad_code, 0, msg)];
    let standard = match root.get("standard").and_then(Json::as_str) {
        Some(s) => s,
        None => return Err(bad(t!("brak pola „standard” (np. \"ITA-MD 1.2\")", "the field “standard” is missing (e.g. \"ITA-MD 1.2\")"))),
    };
    let Some((major, minor)) = parse_version(standard) else {
        return Err(bad(t!(
            "pole „standard” ma postać \"ITA-MD MAJOR.MINOR\", jest \"{standard}\"",
            "the field “standard” has the form \"ITA-MD MAJOR.MINOR\", it is \"{standard}\""
        )));
    };
    if major != super::MAJOR {
        let ours = super::STANDARD;
        let message = if vocabulary {
            t!("słownik deklaruje {standard}; to narzędzie obsługuje {ours}", "the vocabulary declares {standard}; this tool supports {ours}")
        } else {
            t!("plik ustawień deklaruje {standard}; to narzędzie obsługuje {ours}", "the settings file declares {standard}; this tool supports {ours}")
        };
        return Err(vec![Diagnostic::new(major_code, 0, message)]);
    }
    Ok(minor <= super::MINOR)
}

/// The member of `obj` under the Polish or the English key of `key`; both
/// given is an error.
pub(crate) fn field<'a>(obj: &'a Json, key: (&str, &str), errors: &mut Vec<String>) -> Option<&'a Json> {
    let (pl, en) = key;
    match (obj.get(pl), obj.get(en)) {
        (Some(v), Some(_)) if pl != en => {
            errors.push(t!(
                "„{pl}” i „{en}” znaczą to samo; podaj jeden z nich",
                "“{pl}” and “{en}” mean the same; give one of them"
            ));
            Some(v)
        }
        (Some(v), _) | (None, Some(v)) => Some(v),
        (None, None) => None,
    }
}

/// Report every key of `obj` that is not one of `allowed` (either
/// spelling), each message prefixed with `context`.
pub(crate) fn unknown_keys(obj: &Json, allowed: &[(&str, &str)], context: &str, errors: &mut Vec<String>) {
    for (key, _) in obj.as_object().unwrap_or_default() {
        if !allowed.iter().any(|(pl, en)| key == pl || key == en) {
            errors.push(t!("{context}nieznany klucz „{key}”", "{context}unknown key “{key}”"));
        }
    }
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// True if `s` can name a fact: an identifier starting with a lower-case
/// letter or `_` (an upper-case first letter makes a constant).
pub(crate) fn is_fact_name(s: &str) -> bool {
    is_identifier(s) && !is_constant(s)
}

impl Vocabulary {
    /// Parse a vocabulary file's text. Problems are reported as IMD-501
    /// (malformed) or IMD-502 (another major version of the standard).
    pub fn parse(text: &str) -> Result<Vocabulary, Vec<Diagnostic>> {
        let bad = |msg: String| vec![Diagnostic::new("IMD-501", 0, msg)];
        let root = json::parse(text).map_err(|e| bad(t!("niepoprawny JSON ({e})", "invalid JSON ({e})")))?;
        if root.as_object().is_none() {
            return Err(bad(t!("plik słownika musi zawierać obiekt JSON", "a vocabulary file must hold a JSON object")));
        }
        let strict = check_standard(&root, "IMD-501", "IMD-502", true)?;
        let standard = root.get("standard").and_then(Json::as_str).unwrap_or_default().to_string();
        let mut errors = Vec::new();
        if strict {
            unknown_keys(&root, &ROOT_KEYS, "", &mut errors);
        }
        let name = field(&root, ROOT_KEYS[1], &mut errors).and_then(Json::as_str).map(str::to_string);
        let _ = field(&root, ROOT_KEYS[2], &mut errors);
        let Some(fact_pairs) = field(&root, ROOT_KEYS[3], &mut errors).and_then(Json::as_object) else {
            if errors.is_empty() {
                errors.push(t!("brak obiektu „fakty”", "the object “facts” is missing"));
            }
            return Err(errors.into_iter().map(|m| Diagnostic::new("IMD-501", 0, m)).collect());
        };
        let mut facts = Vec::new();
        for (fact, def) in fact_pairs {
            if !is_identifier(fact) {
                errors.push(t!(
                    "„{fact}” nie jest poprawnym identyfikatorem (litery łacińskie bez znaków diakrytycznych, cyfry, „_”)",
                    "“{fact}” is not a valid identifier (Latin letters without diacritics, digits, “_”)"
                ));
                continue;
            }
            if is_constant(fact) || ["and", "or", "not", "in"].contains(&fact.as_str()) {
                errors.push(t!(
                    "„{fact}” nie może być nazwą faktu: nazwa faktu zaczyna się małą literą albo „_”, a słowa wyrażeń są zastrzeżone",
                    "“{fact}” cannot name a fact: a fact name starts with a lower-case letter or “_”, and the words of expressions are reserved"
                ));
                continue;
            }
            if def.as_object().is_none() {
                errors.push(t!("definicja faktu „{fact}” musi być obiektem", "the definition of fact “{fact}” must be an object"));
                continue;
            }
            if strict {
                let context = t!("fakt „{fact}”: ", "fact “{fact}”: ");
                unknown_keys(def, &FACT_KEYS, &context, &mut errors);
            }
            let text_field = |key: (&str, &str), errors: &mut Vec<String>| match field(def, key, errors) {
                None => None,
                Some(Json::String(s)) => Some(s.clone()),
                Some(other) => {
                    let (k, kind) = (key.0, other.type_name());
                    errors.push(t!(
                        "fakt „{fact}”: „{k}” musi być tekstem, jest {kind}",
                        "fact “{fact}”: “{k}” must be a text, it is {kind}"
                    ));
                    None
                }
            };
            let label = text_field(FACT_KEYS[1], &mut errors);
            let description = text_field(FACT_KEYS[2], &mut errors);
            let values_field = field(def, FACT_KEYS[3], &mut errors);
            let kind = match field(def, FACT_KEYS[0], &mut errors).and_then(Json::as_str) {
                Some("logiczny" | "boolean") => FactType::Logical,
                Some("poziom" | "level") => FactType::Level,
                Some(word @ ("wyliczeniowy" | "enum")) => {
                    let values: Option<Vec<String>> = match values_field {
                        Some(Json::Array(items)) if !items.is_empty() => items
                            .iter()
                            .map(|v| v.as_str().filter(|s| is_constant(s)).map(str::to_string))
                            .collect(),
                        _ => None,
                    };
                    match values {
                        Some(v) => FactType::Enum(v),
                        None => {
                            errors.push(t!(
                                "fakt „{fact}”: typ „{word}” wymaga niepustej listy „wartości” złożonej ze stałych (wielka litera na początku)",
                                "fact “{fact}”: the type “{word}” needs a non-empty list “values” of constants (a capital letter first)"
                            ));
                            continue;
                        }
                    }
                }
                Some(other) => {
                    errors.push(t!(
                        "fakt „{fact}”: nieznany typ „{other}” (dozwolone: logiczny, poziom, wyliczeniowy albo boolean, level, enum)",
                        "fact “{fact}”: unknown type “{other}” (allowed: boolean, level, enum or logiczny, poziom, wyliczeniowy)"
                    ));
                    continue;
                }
                None => {
                    errors.push(t!("fakt „{fact}”: brak pola „typ”", "fact “{fact}”: the field “type” is missing"));
                    continue;
                }
            };
            if !matches!(kind, FactType::Enum(_)) && values_field.is_some() {
                errors.push(t!(
                    "fakt „{fact}”: „wartości” dotyczą tylko typu „wyliczeniowy”",
                    "fact “{fact}”: “values” apply only to the type “enum”"
                ));
            }
            facts.push(FactDef { name: fact.clone(), kind, label, description });
        }
        if !errors.is_empty() {
            return Err(errors.into_iter().map(|m| Diagnostic::new("IMD-501", 0, m)).collect());
        }
        Ok(Vocabulary { standard, name, facts, path: None })
    }

    /// Load a vocabulary file from disk.
    pub fn load(path: &Path) -> Result<Vocabulary, Vec<Diagnostic>> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            let shown = path.display();
            vec![Diagnostic::new("IMD-501", 0, t!("nie można odczytać {shown}: {e}", "cannot read {shown}: {e}"))]
        })?;
        let mut v = Vocabulary::parse(&text).map_err(|diags| {
            diags
                .into_iter()
                .map(|mut d| {
                    d.message = format!("{}: {}", path.display(), d.message);
                    d
                })
                .collect::<Vec<_>>()
        })?;
        v.path = Some(path.to_path_buf());
        Ok(v)
    }

    /// The vocabulary file that applies to documents in `dir`: the first
    /// `itamd-slownik.json` or `itamd-vocabulary.json` found in `dir` or a
    /// folder above it (the Polish name wins in a folder holding both).
    pub fn discover(dir: &Path) -> Option<PathBuf> {
        dir.ancestors()
            .flat_map(|d| VOCABULARY_FILES.iter().map(move |f| d.join(f)))
            .find(|p| p.is_file())
    }

    /// The definition of fact `name`.
    pub fn get(&self, name: &str) -> Option<&FactDef> {
        self.facts.iter().find(|f| f.name == name)
    }

    /// The reader-facing label of fact `name`, if the vocabulary gives one.
    pub fn label(&self, name: &str) -> Option<&str> {
        self.get(name).and_then(|f| f.label.as_deref())
    }

    /// The vocabulary's name for messages: `nazwa` / `name`, else the file
    /// name.
    pub fn display_name(&self) -> String {
        if let Some(n) = &self.name {
            return n.clone();
        }
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| VOCABULARY_FILE.to_string())
    }

    /// Problems of the vocabulary under `settings`: a fact of type level
    /// while the settings define no levels (IMD-501).
    pub fn check_settings(&self, settings: Option<&Settings>) -> Vec<Diagnostic> {
        if Settings::or_none(settings).has_levels() {
            return Vec::new();
        }
        let name = self.display_name();
        self.facts
            .iter()
            .filter(|f| f.kind == FactType::Level)
            .map(|f| {
                let fact = &f.name;
                Diagnostic::new(
                    "IMD-501",
                    0,
                    t!(
                        "słownik „{name}”: fakt „{fact}” ma typ „poziom”, a poziomy nie są zdefiniowane w itamd.json",
                        "vocabulary “{name}”: fact “{fact}” has the type “level”, but no levels are defined in itamd.json"
                    ),
                )
            })
            .collect()
    }

    /// Check a fact set against the vocabulary: every fact present (IMD-503),
    /// nothing extra (IMD-504), every value of its type (IMD-505). The values
    /// of a level fact are the levels of `settings`.
    pub fn validate(&self, facts: &Facts, settings: Option<&Settings>) -> Vec<Diagnostic> {
        let levels = &Settings::or_none(settings).levels;
        let lang = i18n::lang();
        let mut out = Vec::new();
        for def in &self.facts {
            let name = &def.name;
            let Some(value) = facts.get(name) else {
                out.push(Diagnostic::new(
                    "IMD-503",
                    0,
                    t!("brak faktu „{name}” w zestawie faktów", "fact “{name}” is missing from the fact set"),
                ));
                continue;
            };
            let ok = match (&def.kind, value) {
                (FactType::Logical, Value::Bool(_)) => true,
                (FactType::Level, Value::Text(s)) => levels.contains(s),
                (FactType::Enum(values), Value::Text(s)) => s.is_empty() || values.contains(s),
                _ => false,
            };
            if !ok {
                let shown = match value {
                    Value::Bool(b) => b.to_string(),
                    Value::Text(s) => format!("\"{s}\""),
                };
                let or = i18n::pick("albo", "or");
                let expected = match &def.kind {
                    FactType::Logical => format!("true {or} false"),
                    FactType::Level => levels.join(", "),
                    FactType::Enum(values) => format!("{} {or} \"\"", values.join(", ")),
                };
                let kind = def.kind.word_in(lang);
                out.push(Diagnostic::new(
                    "IMD-505",
                    0,
                    t!(
                        "fakt „{name}” (typ {kind}) ma wartość {shown}; oczekiwano: {expected}",
                        "fact “{name}” (type {kind}) has the value {shown}; expected: {expected}"
                    ),
                ));
            }
        }
        for name in facts.keys() {
            if self.get(name).is_none() {
                let vocabulary = self.display_name();
                out.push(Diagnostic::new(
                    "IMD-504",
                    0,
                    t!(
                        "fakt „{name}” nie należy do słownika „{vocabulary}”",
                        "fact “{name}” does not belong to the vocabulary “{vocabulary}”"
                    ),
                ));
            }
        }
        out
    }

    /// Every constant the vocabulary names (the values of its enum facts).
    pub fn constants(&self) -> impl Iterator<Item = &str> {
        self.facts.iter().flat_map(|f| match &f.kind {
            FactType::Enum(values) => values.iter().map(String::as_str).collect::<Vec<_>>(),
            _ => Vec::new(),
        })
    }
}

/// Read a fact set from JSON text: an object of fact values, or an object
/// whose `fakty` (or `facts`) member holds them — so a generator's manifest
/// can be used directly. `true`/`false` are logical facts, strings are text
/// facts, `null` is an empty text (not set). Other values are IMD-505;
/// unreadable JSON is IMD-506.
pub fn parse_facts(text: &str) -> Result<Facts, Vec<Diagnostic>> {
    let root = json::parse(text)
        .map_err(|e| vec![Diagnostic::new("IMD-506", 0, t!("niepoprawny JSON ({e})", "invalid JSON ({e})"))])?;
    let holder = match (root.get("fakty"), root.get("facts")) {
        (Some(f @ Json::Object(_)), _) | (None, Some(f @ Json::Object(_))) => f,
        _ => &root,
    };
    let Some(pairs) = holder.as_object() else {
        return Err(vec![Diagnostic::new(
            "IMD-506",
            0,
            t!("plik faktów musi zawierać obiekt JSON", "a fact set file must hold a JSON object"),
        )]);
    };
    let mut facts = Facts::new();
    let mut errors = Vec::new();
    for (name, value) in pairs {
        let v = match value {
            Json::Bool(b) => Value::Bool(*b),
            Json::String(s) => Value::Text(s.clone()),
            Json::Null => Value::Text(String::new()),
            other => {
                let kind = other.type_name();
                errors.push(Diagnostic::new(
                    "IMD-505",
                    0,
                    t!(
                        "fakt „{name}” ma wartość typu {kind}; fakty są logiczne albo tekstowe",
                        "fact “{name}” has a value of the type {kind}; facts are logical or texts"
                    ),
                ));
                continue;
            }
        };
        facts.insert(name.clone(), v);
    }
    if errors.is_empty() {
        Ok(facts)
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::with_lang;

    const GOOD: &str = r#"{
        "standard": "ITA-MD 1.2",
        "name": "service catalogue",
        "facts": {
            "plan": {"type": "level", "label": "Plan", "description": "The service plan"},
            "express": {"type": "boolean", "label": "Express"},
            "delivery": {"type": "enum", "values": ["Courier", "Pickup"]}
        }
    }"#;

    const GOOD_PL: &str = r#"{
        "standard": "ITA-MD 1.2",
        "nazwa": "service catalogue",
        "fakty": {
            "plan": {"typ": "poziom", "etykieta": "Plan", "opis": "The service plan"},
            "express": {"typ": "logiczny", "etykieta": "Express"},
            "delivery": {"typ": "wyliczeniowy", "wartości": ["Courier", "Pickup"]}
        }
    }"#;

    fn settings() -> Settings {
        Settings::parse(r#"{"levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]}}"#).unwrap()
    }

    fn codes(r: Result<Vocabulary, Vec<Diagnostic>>) -> Vec<&'static str> {
        r.err().unwrap().iter().map(|d| d.code).collect()
    }

    #[test]
    fn test_parse_good_vocabulary_in_both_languages() {
        let v = Vocabulary::parse(GOOD).unwrap();
        assert_eq!(v.facts.len(), 3);
        assert_eq!(v.label("plan"), Some("Plan"));
        assert_eq!(v.get("delivery").unwrap().kind, FactType::Enum(vec!["Courier".into(), "Pickup".into()]));
        assert_eq!(v.display_name(), "service catalogue");
        assert!(v.get("nope").is_none());
        assert_eq!(v.constants().collect::<Vec<_>>(), ["Courier", "Pickup"]);
        assert_eq!(Vocabulary::parse(GOOD_PL).unwrap(), v);
        for version in ["1.0", "1.1", "1.2"] {
            let text = GOOD.replace("ITA-MD 1.2", &format!("ITA-MD {version}"));
            assert!(Vocabulary::parse(&text).is_ok(), "{version}");
        }
    }

    #[test]
    fn test_vocabulary_errors() {
        assert_eq!(codes(Vocabulary::parse("{")), ["IMD-501"]);
        assert_eq!(codes(Vocabulary::parse("[]")), ["IMD-501"]);
        assert_eq!(codes(Vocabulary::parse(r#"{"facts": {}}"#)), ["IMD-501"]);
        assert_eq!(codes(Vocabulary::parse(r#"{"standard": "1.0", "facts": {}}"#)), ["IMD-501"]);
        assert_eq!(codes(Vocabulary::parse(r#"{"standard": "ITA-MD 2.0", "facts": {}}"#)), ["IMD-502"]);
        assert_eq!(codes(Vocabulary::parse(r#"{"standard": "ITA-MD 1.2"}"#)), ["IMD-501"]);
        let bad_facts = r#"{"standard": "ITA-MD 1.2", "facts": {
            "przesyłka": {"type": "boolean"},
            "Express": {"type": "boolean"},
            "a": {"type": "number"},
            "b": {"type": "enum"},
            "c": {"type": "enum", "values": ["green"]},
            "d": {},
            "e": {"type": "boolean", "lable": "x"},
            "f": {"type": "boolean", "values": ["Courier"]},
            "g": "boolean",
            "h": {"type": "boolean", "typ": "logiczny"}
        }}"#;
        assert_eq!(codes(Vocabulary::parse(bad_facts)).len(), 10);
        // A newer MINOR may add keys; they are ignored.
        let newer = r#"{"standard": "ITA-MD 1.7", "constants": [], "facts": {"a": {"type": "boolean", "colour": "x"}}}"#;
        assert!(Vocabulary::parse(newer).is_ok());
        let unknown_root = r#"{"standard": "ITA-MD 1.2", "constants": [], "facts": {}}"#;
        assert_eq!(codes(Vocabulary::parse(unknown_root)), ["IMD-501"]);
        let both = r#"{"standard": "ITA-MD 1.2", "fakty": {}, "facts": {}}"#;
        assert_eq!(codes(Vocabulary::parse(both)), ["IMD-501"]);
    }

    #[test]
    fn test_level_facts_need_levels_in_settings() {
        let v = Vocabulary::parse(GOOD).unwrap();
        assert!(v.check_settings(Some(&settings())).is_empty());
        let without = v.check_settings(None);
        assert_eq!(without.iter().map(|d| d.code).collect::<Vec<_>>(), ["IMD-501"]);
        with_lang(Lang::En, || {
            assert_eq!(
                v.check_settings(None)[0].message,
                "vocabulary “service catalogue”: fact “plan” has the type “level”, but no levels are defined in itamd.json"
            );
        });
    }

    #[test]
    fn test_discover_walks_up_and_prefers_the_polish_name() {
        let root = std::env::temp_dir().join(format!("mdfiles_itamd_vocab_discover_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let deep = root.join("a").join("b");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(root.join("itamd-vocabulary.json"), GOOD).unwrap();
        assert_eq!(Vocabulary::discover(&deep), Some(root.join("itamd-vocabulary.json")));
        std::fs::write(root.join(VOCABULARY_FILE), GOOD_PL).unwrap();
        assert_eq!(Vocabulary::discover(&deep), Some(root.join(VOCABULARY_FILE)));
        let loaded = Vocabulary::load(&root.join(VOCABULARY_FILE)).unwrap();
        assert_eq!(loaded.path, Some(root.join(VOCABULARY_FILE)));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn test_parse_facts_plain_and_manifest() {
        let f = parse_facts(r#"{"plan": "Standard", "express": true, "delivery": null}"#).unwrap();
        assert_eq!(f["plan"], Value::Text("Standard".into()));
        assert_eq!(f["express"], Value::Bool(true));
        assert_eq!(f["delivery"], Value::Text(String::new()));
        let m = parse_facts(r#"{"profile": "x", "facts": {"plan": "Premium"}}"#).unwrap();
        assert_eq!(m.len(), 1);
        let p = parse_facts(r#"{"fakty": {"express": false}}"#).unwrap();
        assert_eq!(p["express"], Value::Bool(false));
        assert_eq!(parse_facts("nope").unwrap_err()[0].code, "IMD-506");
        assert_eq!(parse_facts("[1]").unwrap_err()[0].code, "IMD-506");
        assert_eq!(parse_facts(r#"{"n": 3}"#).unwrap_err()[0].code, "IMD-505");
    }

    #[test]
    fn test_validate_fact_set() {
        let v = Vocabulary::parse(GOOD).unwrap();
        let s = settings();
        let ok = parse_facts(r#"{"plan": "Standard", "express": false, "delivery": ""}"#).unwrap();
        assert!(v.validate(&ok, Some(&s)).is_empty());
        let bad = parse_facts(r#"{"plan": "Gold", "express": "yes", "extra": true}"#).unwrap();
        let codes: Vec<_> = v.validate(&bad, Some(&s)).iter().map(|d| d.code).collect();
        assert_eq!(codes, ["IMD-505", "IMD-505", "IMD-503", "IMD-504"]);
        with_lang(Lang::Pl, || {
            assert_eq!(
                v.validate(&bad, Some(&s))[0].message,
                "fakt „plan” (typ poziom) ma wartość \"Gold\"; oczekiwano: Basic, Standard, Premium"
            );
        });
        with_lang(Lang::En, || {
            assert_eq!(
                v.validate(&bad, Some(&s))[1].message,
                "fact “express” (type boolean) has the value \"yes\"; expected: true or false"
            );
        });
    }
}
