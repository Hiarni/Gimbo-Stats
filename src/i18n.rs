//! UI strings. Every locale lives in `locales/<code>.toml` (embedded at build time); keys are
//! `section.key`. Missing keys fall back to English. The language comes from the config or, for
//! "auto", from the Windows UI language.

use std::cell::RefCell;
use std::collections::HashMap;

/// (code, autonym, embedded TOML). The order is the order of the Language menu.
pub const LOCALES: &[(&str, &str, &str)] = &[
    ("en", "English", include_str!("../locales/en.toml")),
    ("de", "Deutsch", include_str!("../locales/de.toml")),
];

thread_local! {
    static TABLE: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static FALLBACK: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static CURRENT: RefCell<String> = RefCell::new(String::from("en"));
    /// translated text -> key of the active locale (stable names for texts on screen)
    static REVERSE: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

fn flatten(prefix: &str, v: &toml::Value, out: &mut HashMap<String, String>) {
    match v {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let key = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                flatten(&key, v, out);
            }
        }
        toml::Value::String(s) => {
            out.insert(prefix.to_string(), s.clone());
        }
        other => {
            out.insert(prefix.to_string(), other.to_string());
        }
    }
}

fn parse(code: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Some((_, _, text)) = LOCALES.iter().find(|(c, _, _)| *c == code) {
        // a whole document is a table (`Value` parses only a single value expression)
        match text.parse::<toml::Table>() {
            Ok(t) => flatten("", &toml::Value::Table(t), &mut out),
            Err(e) => crate::log!("locale {code}: parse error: {e}"),
        }
    }
    out
}

/// Windows UI language -> locale code: German for every German variant, English otherwise.
pub fn detect() -> &'static str {
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    if id & 0x3FF == 0x07 { "de" } else { "en" }
}

/// Activate a locale ("auto" picks the Windows UI language); `Config::sanitize` has already
/// turned a regional or removed one ("de-CH", "tr") into one of `LOCALES`.
pub fn set_language(code: &str) {
    let code = if code == "auto" || code.is_empty() { detect() } else { code };
    // every settings change passes here: the table is parsed only when the language changes
    if CURRENT.with(|c| *c.borrow() == code) && TABLE.with(|t| !t.borrow().is_empty()) {
        return;
    }
    FALLBACK.with(|f| {
        if f.borrow().is_empty() {
            *f.borrow_mut() = parse("en");
        }
    });
    let table = parse(code);
    let mut reverse: HashMap<String, String> = HashMap::new();
    for (k, v) in &table {
        // the first key in sort order wins, so a text shared by two keys always maps the same
        match reverse.get(v) {
            Some(old) if old <= k => {}
            _ => {
                reverse.insert(v.clone(), k.clone());
            }
        }
    }
    REVERSE.with(|r| *r.borrow_mut() = reverse);
    TABLE.with(|t| *t.borrow_mut() = table);
    CURRENT.with(|c| *c.borrow_mut() = code.to_string());
}

/// Code of the active locale ("de", "en").
pub fn current() -> String {
    CURRENT.with(|c| c.borrow().clone())
}

/// The active language writes decimals with a comma ("0,5" in German).
pub fn decimal_comma() -> bool {
    current() == "de"
}

/// The key has a text (in the language or in the English fallback).
pub fn has(key: &str) -> bool {
    TABLE.with(|t| t.borrow().contains_key(key)) || FALLBACK.with(|f| f.borrow().contains_key(key))
}

/// Translated string for `key`, English if the locale lacks it, the key itself if nobody has it
/// (also before `set_language` and on threads other than the UI thread: the tables are per thread).
pub fn t(key: &str) -> String {
    if let Some(s) = TABLE.with(|t| t.borrow().get(key).cloned()) {
        return s;
    }
    if let Some(s) = FALLBACK.with(|f| f.borrow().get(key).cloned()) {
        return s;
    }
    key.to_string()
}

/// The key of a translated text of the active locale ("Verlauf" -> "popup.history"), so a
/// name taken from the screen stays the same in every language.
pub fn key_of(text: &str) -> Option<String> {
    REVERSE.with(|r| r.borrow().get(text).cloned())
}

/// `t(key)` with `{name}` placeholders replaced.
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(key);
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), value);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every embedded locale parses, carries every English key with the same placeholders,
    /// and no key English lacks.
    #[test]
    fn locales_are_complete() {
        let en = parse("en");
        assert!(!en.is_empty());
        for (code, _, text) in LOCALES {
            text.parse::<toml::Table>().unwrap_or_else(|e| panic!("{code}: {e}"));
            let table = parse(code);
            for (key, value) in &en {
                let other = table.get(key).unwrap_or_else(|| panic!("{code}: missing {key}"));
                for ph in value.split('{').skip(1).filter_map(|s| s.split('}').next()) {
                    assert!(other.contains(&format!("{{{ph}}}")), "{code}: {key} lacks {{{ph}}}");
                }
            }
            for key in table.keys() {
                assert!(en.contains_key(key), "{code}: extra key {key}");
            }
        }
    }

    /// Every key the code names has a text: a missing one would show as "settings.open" itself.
    #[test]
    fn every_key_in_the_code_has_a_text() {
        // names of parts and files, not texts
        const NO_TEXT: &[&str] = &["popup.history", "popup.usage_why", "popup.clock_p", "popup.clock_e", "drives.bmp", "traffic.bmp", "temps.bmp", "traffic.csv", "alerts.csv", "settings.page_"];
        fn sources(dir: &std::path::Path, out: &mut String) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    sources(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push_str(&std::fs::read_to_string(&p).unwrap());
                }
            }
        }
        let mut code = String::new();
        sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut code);
        let en = parse("en");
        let sections: std::collections::HashSet<&str> = en.keys().filter_map(|k| k.split_once('.')).map(|k| k.0).collect();
        let is_key = |s: &str| s.split_once('.').is_some_and(|(a, b)| sections.contains(a) && !b.is_empty() && b.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'));
        let mut seen = 0;
        // (between any two quotes: a text cut the wrong way round is no key)
        for s in code.split('"').filter(|s| is_key(s)) {
            assert!(en.contains_key(s) || NO_TEXT.contains(&s), "no text for {s}");
            seen += 1;
        }
        assert!(seen > 400, "{seen}");
    }

    /// Texts that send the user to a page of the settings name one that exists.
    #[test]
    fn texts_name_settings_pages_that_exist() {
        // pages of the Windows settings
        const WINDOWS: &[&str] = &["Apps", "Personalisierung", "Personalization", "Barrierefreiheit", "Accessibility"];
        for (code, settings) in [("de", "Einstellungen > "), ("en", "Settings > ")] {
            let table = parse(code);
            let pages: Vec<&str> = table.iter().filter(|(k, _)| k.starts_with("settings.page_")).map(|(_, v)| v.as_str()).collect();
            for (key, text) in &table {
                for rest in text.split(settings).skip(1) {
                    assert!(pages.iter().chain(WINDOWS).any(|p| rest.starts_with(p)), "{code}: {key}: {text}");
                }
            }
        }
    }

    /// Uninstalling with "yes" deletes the settings folder: the question names all that is in it.
    #[test]
    fn the_uninstall_question_names_everything_it_deletes() {
        for (code, words) in [("de", ["Einstellungen", "statistik", "Temperaturverlauf", "Warnungen", "Protokoll"]), ("en", ["settings", "statistics", "temperature history", "alerts", "log"])] {
            let text = &parse(code)["install.remove_settings"];
            assert!(words.iter().all(|w| text.contains(w)), "{code}: {text}");
        }
    }
}
