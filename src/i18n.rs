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
        // a whole document is a table (toml 0.9 parses `Value` as a single value expression)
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

/// Activate a locale ("auto" picks the Windows UI language).
pub fn set_language(code: &str) {
    let code = if code == "auto" || code.is_empty() { detect() } else { code };
    // settings from before the clean-up may name a regional or a removed locale ("de-CH", "tr")
    let code = if LOCALES.iter().any(|(c, _, _)| *c == code) {
        code
    } else if code.starts_with("de") {
        "de"
    } else {
        "en"
    };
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

/// True when the active language writes decimals with a comma ("0,5" in German), false for
/// a point (English).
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
}
