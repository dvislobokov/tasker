//! One language for the entire session, including background workers.
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    Ru,
    Es,
    It,
    Ja,
}

impl Language {
    pub fn from_tag(tag: &str) -> Self {
        // Accept BCP 47 tags and POSIX locales such as es_MX.UTF-8.
        let primary = tag
            .trim()
            .split(['-', '_', '.', '@', ':'])
            .next()
            .unwrap_or_default();
        match primary.to_ascii_lowercase().as_str() {
            "ru" => Self::Ru,
            "es" => Self::Es,
            "it" => Self::It,
            "ja" => Self::Ja,
            _ => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
            Self::Es => "es",
            Self::It => "it",
            Self::Ja => "ja",
        }
    }

    pub fn uses_decimal_comma(self) -> bool {
        matches!(self, Self::Ru | Self::Es | Self::It)
    }

    pub fn font_family(self) -> &'static str {
        if self == Self::Ja {
            "Tasker JP"
        } else {
            "Inter"
        }
    }
}

static LANGUAGE: OnceLock<Language> = OnceLock::new();

pub fn current() -> Language {
    *LANGUAGE.get_or_init(|| {
        let locale = sys_locale::get_locale();
        Language::from_tag(locale.as_deref().unwrap_or_default())
    })
}

/// Optional single-launch override. It never writes a setting to disk.
pub fn select(tag: &str) {
    let _ = LANGUAGE.set(Language::from_tag(tag));
}

pub mod text {
    include!(concat!(env!("OUT_DIR"), "/messages.rs"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regional_variants_and_missing_or_unsupported_locales() {
        for (locale, expected) in [
            ("en-GB", "en"),
            ("RU_ru.UTF-8", "ru"),
            ("ru", "ru"),
            ("es-419", "es"),
            ("es_MX.UTF-8", "es"),
            ("it-CH", "it"),
            ("ja-JP", "ja"),
            ("ja_JP.UTF-8@calendar", "ja"),
            ("", "en"),
            ("C", "en"),
            ("POSIX", "en"),
            ("fr-FR", "en"),
            ("not-a-locale", "en"),
            ("japanese", "en"),
        ] {
            assert_eq!(Language::from_tag(locale).code(), expected, "{locale}");
        }
    }
}
