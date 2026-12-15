//! The language of the tools' user interface: Polish on a system whose user
//! interface language is Polish, English everywhere else.
//!
//! One place decides it for every tool of the suite (mdread's window, the
//! converters' messages, ITA-MD diagnostics and annotations):
//!
//! 1. a thread's override ([`with_lang`]) — tests, or a caller that renders
//!    a document in a fixed language;
//! 2. the `MDFILES_LANG` environment variable (`pl` or `en`);
//! 3. the operating system: on Windows the user's UI language
//!    (`GetUserDefaultUILanguage`), elsewhere `LC_ALL`, `LC_MESSAGES` or
//!    `LANG` starting with `pl`.
//!
//! Texts are chosen with [`pick`] or, with formatting, the [`t!`](crate::t)
//! macro: `t!("brak faktu „{name}”", "fact “{name}” is missing")`.

use std::cell::Cell;
use std::sync::OnceLock;

/// A user-interface language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Pl,
}

impl Lang {
    /// The language code: `en` or `pl`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pl => "pl",
        }
    }

    /// `pl` / `en` (any case, a region suffix such as `pl_PL.UTF-8` or
    /// `en-GB` allowed); `None` for anything else.
    pub fn parse(text: &str) -> Option<Lang> {
        let code = text.trim().get(..2)?.to_ascii_lowercase();
        match code.as_str() {
            "pl" => Some(Lang::Pl),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

thread_local! {
    static OVERRIDE: Cell<Option<Lang>> = const { Cell::new(None) };
}

/// The language texts are produced in now.
pub fn lang() -> Lang {
    OVERRIDE.with(Cell::get).unwrap_or_else(|| {
        static DETECTED: OnceLock<Lang> = OnceLock::new();
        *DETECTED.get_or_init(detect)
    })
}

/// Run `f` with texts in `lang` on this thread (restored afterwards, also
/// when `f` panics).
pub fn with_lang<R>(lang: Lang, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<Lang>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.with(|o| o.set(self.0));
        }
    }
    let _restore = Restore(OVERRIDE.with(|o| o.replace(Some(lang))));
    f()
}

/// `pl` or `en`, whichever the current language is.
pub fn pick<'a>(pl: &'a str, en: &'a str) -> &'a str {
    match lang() {
        Lang::Pl => pl,
        Lang::En => en,
    }
}

/// The language from `MDFILES_LANG`, else the operating system's.
pub fn detect() -> Lang {
    std::env::var("MDFILES_LANG").ok().as_deref().and_then(Lang::parse).unwrap_or_else(system_lang)
}

/// The operating system's user-interface language (English when unknown).
pub fn system_lang() -> Lang {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // SAFETY: a parameterless Win32 call that only returns a LANGID.
        let langid = unsafe { GetUserDefaultUILanguage() };
        // The primary language is the low 10 bits; 0x15 is Polish.
        if langid & 0x3ff == 0x15 {
            Lang::Pl
        } else {
            Lang::En
        }
    }
    #[cfg(not(windows))]
    {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|v| std::env::var(v).ok())
            .find(|v| !v.is_empty())
            .and_then(|v| Lang::parse(&v))
            .unwrap_or(Lang::En)
    }
}

/// A formatted text in the current language:
/// `t!("Zapisano: {name}", "Saved: {name}")`. Both literals take the same
/// arguments (inline `{name}` captures or trailing arguments).
#[macro_export]
macro_rules! t {
    ($pl:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        match $crate::i18n::lang() {
            $crate::i18n::Lang::Pl => format!($pl $(, $arg)*),
            $crate::i18n::Lang::En => format!($en $(, $arg)*),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_codes() {
        assert_eq!(Lang::parse("pl"), Some(Lang::Pl));
        assert_eq!(Lang::parse("pl_PL.UTF-8"), Some(Lang::Pl));
        assert_eq!(Lang::parse("EN-gb"), Some(Lang::En));
        assert_eq!(Lang::parse("de"), None);
        assert_eq!(Lang::parse(""), None);
    }

    #[test]
    fn test_override_and_macro() {
        let name = "x";
        with_lang(Lang::Pl, || {
            assert_eq!(lang(), Lang::Pl);
            assert_eq!(t!("brak „{name}”", "missing “{name}”"), "brak „x”");
            assert_eq!(pick("tak", "yes"), "tak");
            // Nested overrides restore the outer one.
            with_lang(Lang::En, || assert_eq!(t!("{} pl", "{} en", 2), "2 en"));
            assert_eq!(lang(), Lang::Pl);
        });
    }
}
