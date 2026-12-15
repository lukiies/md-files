//! The texts of mdread's page script — the tray, its dialogs and the
//! published-address notice — in Polish and English.
//!
//! One table holds every text the page shows; [`page_texts_json`] hands the
//! page the texts of the current language (see [`md_core::i18n`]), the way
//! `__DARK__` hands it the colour scheme. The page reads them with `T(key)`
//! and fills `{name}`-style placeholders itself. Texts that Rust formats
//! (notices, errors, the save dialog) use `md_core::t!` where they are made.

/// `(key, Polish, English)` for every text of the page script.
pub const PAGE_TEXTS: &[(&str, &str, &str)] = &[
    // The tray: tooltips and button labels.
    ("tray_label", "Zapisz i udostępnij dokument", "Save and share the document"),
    ("tray_handle", "Zapisz / eksportuj", "Save / export"),
    ("save_md_tip", "Zapisz jako Markdown (Ctrl+S)", "Save as Markdown (Ctrl+S)"),
    ("save_md", "MD", "MD"),
    ("save_html_tip", "Zapisz jako HTML (Ctrl+H)", "Save as HTML (Ctrl+H)"),
    ("save_html", "HTML", "HTML"),
    ("save_docx_tip", "Zapisz jako Word (Ctrl+W)", "Save as Word (Ctrl+W)"),
    ("save_docx", "DOCX", "DOCX"),
    ("publish_tip", "Eksport na serwer WWW", "Export to a web server"),
    ("publish", "Eksport", "Export"),
    ("settings_tip", "Ustawienia eksportu", "Export settings"),
    ("settings", "Ustaw.", "Settings"),
    // Dialog buttons.
    ("cancel", "Anuluj", "Cancel"),
    ("save", "Zapisz", "Save"),
    ("send", "Wyślij", "Send"),
    ("replace", "Zastąp", "Replace"),
    ("copy", "Kopiuj", "Copy"),
    ("open", "Otwórz", "Open"),
    ("close", "Zamknij", "Close"),
    // The export settings dialog (titled with `settings_tip`).
    ("target_label", "Miejsce docelowe (jak w scp: host:/folder/)", "Destination (as in scp: host:/folder/)"),
    ("target_example", "www:/var/www/strona/", "www:/var/www/site/"),
    ("url_label", "Adres publiczny tego folderu", "Public address of this folder"),
    ("url_example", "https://strona.example.com", "https://site.example.com"),
    (
        "settings_note",
        "Host to nazwa z ~/.ssh/config; połączenie używa Twojego klucza i known_hosts. Puste pola wyłączają eksport.",
        "The host is a name from ~/.ssh/config; the connection uses your key and known_hosts. Empty fields switch the export off.",
    ),
    // The publish dialog (titled with `publish_tip`).
    ("name_label", "Nazwa pliku na serwerze", "File name on the server"),
    // A file of that name is already there.
    ("exists_title", "Plik już jest na serwerze", "The file is already on the server"),
    (
        "exists_question",
        "Na serwerze jest już plik {name}. Zastąpić go nową wersją?",
        "The server already has a file {name}. Replace it with the new version?",
    ),
    // Published: the address for others.
    ("published_title", "Opublikowano", "Published"),
    ("published_label", "Adres dla innych", "Address for others"),
    ("published_copied", "Adres jest już w schowku.", "The address is already on the clipboard."),
    ("published_copy_hint", "Użyj przycisku Kopiuj, aby skopiować adres.", "Use the Copy button to copy the address."),
];

/// The page texts in the current language as a JavaScript object literal
/// (`{"key": "text", …}`), safe to put inside a script.
pub fn page_texts_json() -> String {
    let entries: Vec<String> = PAGE_TEXTS
        .iter()
        .map(|(key, pl, en)| format!("{}: {}", crate::js_string(key), crate::js_string(md_core::i18n::pick(pl, en))))
        .collect();
    format!("{{{}}}", entries.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_core::i18n::{with_lang, Lang};

    #[test]
    fn test_every_text_has_both_languages_and_a_unique_key() {
        let mut keys = std::collections::HashSet::new();
        for (key, pl, en) in PAGE_TEXTS {
            assert!(!pl.trim().is_empty() && !en.trim().is_empty(), "{key}: a language is missing");
            assert!(keys.insert(*key), "{key}: key used twice");
            // A placeholder in one language is in the other too.
            let placeholders = |text: &str| -> Vec<String> {
                text.split('{').skip(1).filter_map(|rest| rest.split_once('}')).map(|(name, _)| name.to_string()).collect()
            };
            assert_eq!(placeholders(pl), placeholders(en), "{key}: placeholders differ");
        }
    }

    #[test]
    fn test_page_texts_follow_the_language() {
        let pl = with_lang(Lang::Pl, page_texts_json);
        let en = with_lang(Lang::En, page_texts_json);
        assert!(pl.contains(r#""settings": "Ustaw.""#) && pl.contains(r#""publish": "Eksport""#), "{pl}");
        assert!(en.contains(r#""settings": "Settings""#) && en.contains(r#""publish": "Export""#), "{en}");
        assert!(pl.starts_with('{') && pl.ends_with('}'));
    }
}
