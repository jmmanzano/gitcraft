//! Interface language and translations. Untranslated keys fall back to English.
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    English,
    SpanishSpain,
}

static LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub fn set_language(language: Language) {
    LANGUAGE.store(
        u8::from(language == Language::SpanishSpain),
        Ordering::Relaxed,
    );
}

pub fn is_spanish() -> bool {
    LANGUAGE.load(Ordering::Relaxed) == 1
}

pub fn tr(text: &str) -> &str {
    if is_spanish() { spanish(text) } else { text }
}

/// Format a relative time for display, keeping Git data independent of the UI language.
pub fn relative_time(time: i64, now: i64) -> String {
    if !is_spanish() {
        return crate::git::relative_time(time, now);
    }
    let secs = (now - time).max(0);
    let (n, singular, plural) = match secs {
        0..60 => return "ahora mismo".to_owned(),
        60..3_600 => (secs / 60, "minuto", "minutos"),
        3_600..86_400 => (secs / 3_600, "hora", "horas"),
        86_400..604_800 => (secs / 86_400, "día", "días"),
        604_800..2_629_800 => (secs / 604_800, "semana", "semanas"),
        2_629_800..31_557_600 => (secs / 2_629_800, "mes", "meses"),
        _ => (secs / 31_557_600, "año", "años"),
    };
    format!("hace {n} {}", if n == 1 { singular } else { plural })
}

fn spanish(text: &str) -> &str {
    static CATALOG: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let catalog = CATALOG.get_or_init(|| {
        include_str!("i18n/es-ES.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .collect()
    });
    catalog.get(text).copied().unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_no_missing_or_duplicate_entries() {
        let mut keys = std::collections::HashSet::new();
        for line in include_str!("i18n/es-ES.tsv").lines() {
            let (key, value) = line.split_once('\t').unwrap();
            assert!(!key.is_empty() && !value.is_empty());
            assert!(keys.insert(key), "duplicate translation: {key}");
        }
    }

    #[test]
    fn translations_preserve_git_terms_and_fall_back() {
        assert_eq!(spanish("Changed files"), "Archivos modificados");
        assert_eq!(spanish("Revert commit"), "Revertir commit");
        assert_eq!(spanish("unknown text"), "unknown text");
    }

    #[test]
    fn language_setting_round_trips_and_old_settings_default_to_english() {
        let old: crate::settings::Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.language, Language::English);
        let settings = crate::settings::Settings {
            language: Language::SpanishSpain,
            ..old
        };
        let encoded = serde_json::to_string(&settings).unwrap();
        let decoded: crate::settings::Settings = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.language, Language::SpanishSpain);
    }
}
