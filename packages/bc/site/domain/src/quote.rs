use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use sk_kernel::Language;

use crate::ValidationError;
use crate::error::{non_empty, optional};

/// Names a quote in content files and across imports: `saint-exupery-perfection`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuoteSlug(String);

impl QuoteSlug {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for QuoteSlug {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let valid = !value.is_empty()
            && !value.starts_with('-')
            && !value.ends_with('-')
            && !value.contains("--")
            && value
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

        if valid {
            Ok(Self(value.to_owned()))
        } else {
            Err(ValidationError::InvalidSlug {
                value: value.to_owned(),
            })
        }
    }
}

impl fmt::Display for QuoteSlug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The language a quote was first written in, as an ISO 639 code: often a
/// language the website is not published in (`zh`, `he`, `la`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OriginalLanguage(String);

impl OriginalLanguage {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether a text in `language` is the original rather than a translation.
    pub fn is(&self, language: Language) -> bool {
        self.0 == language.code()
    }
}

impl FromStr for OriginalLanguage {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if (2..=3).contains(&value.len()) && value.chars().all(|c| c.is_ascii_lowercase()) {
            Ok(Self(value.to_owned()))
        } else {
            Err(ValidationError::InvalidLanguageCode {
                value: value.to_owned(),
            })
        }
    }
}

/// A quote as it reads in one language, with its attribution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuoteTranslation {
    text: String,
    author: String,
    work: Option<String>,
    date: Option<String>,
    translation_note: Option<String>,
}

impl QuoteTranslation {
    /// `date` is a year or a passage (`1939`, `XIII, 3`); `translation_note`
    /// says who translated the text, or from which language
    /// (`traduction Louis Segond`, `translated from French`). Blank optional
    /// values are absent.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the text or the author is blank.
    pub fn new(
        text: &str,
        author: &str,
        work: Option<&str>,
        date: Option<&str>,
        translation_note: Option<&str>,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            text: non_empty("quote text", text)?,
            author: non_empty("quote author", author)?,
            work: optional(work),
            date: optional(date),
            translation_note: optional(translation_note),
        })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn work(&self) -> Option<&str> {
        self.work.as_deref()
    }

    pub fn date(&self) -> Option<&str> {
        self.date.as_deref()
    }

    pub fn translation_note(&self) -> Option<&str> {
        self.translation_note.as_deref()
    }
}

/// A passage the owner keeps, in each language of the website.
///
/// A text that is not in the original language always says it is a
/// translation, so a reader never takes it for the author's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote {
    slug: QuoteSlug,
    original_language: OriginalLanguage,
    translations: BTreeMap<Language, QuoteTranslation>,
}

impl Quote {
    /// # Errors
    ///
    /// - [`ValidationError::NoTranslation`] without any text;
    /// - [`ValidationError::DuplicateTranslation`] when a language comes twice;
    /// - [`ValidationError::MissingTranslationNote`] when a translated text
    ///   does not say so;
    /// - [`ValidationError::UnexpectedTranslationNote`] when the original text
    ///   carries a translation note.
    pub fn new(
        slug: QuoteSlug,
        original_language: OriginalLanguage,
        translations: impl IntoIterator<Item = (Language, QuoteTranslation)>,
    ) -> Result<Self, ValidationError> {
        let mut by_language = BTreeMap::new();

        for (language, translation) in translations {
            let is_original = original_language.is(language);

            match (is_original, translation.translation_note.is_some()) {
                (false, false) => return Err(ValidationError::MissingTranslationNote { language }),
                (true, true) => {
                    return Err(ValidationError::UnexpectedTranslationNote { language });
                }
                _ => {}
            }

            if by_language.insert(language, translation).is_some() {
                return Err(ValidationError::DuplicateTranslation { language });
            }
        }

        if by_language.is_empty() {
            return Err(ValidationError::NoTranslation);
        }

        Ok(Self {
            slug,
            original_language,
            translations: by_language,
        })
    }

    pub fn slug(&self) -> &QuoteSlug {
        &self.slug
    }

    pub fn original_language(&self) -> &OriginalLanguage {
        &self.original_language
    }

    pub fn translation(&self, language: Language) -> Option<&QuoteTranslation> {
        self.translations.get(&language)
    }

    pub fn translations(&self) -> impl Iterator<Item = (Language, &QuoteTranslation)> {
        self.translations
            .iter()
            .map(|(language, translation)| (*language, translation))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slug() -> QuoteSlug {
        "gall-systems".parse().expect("valid slug")
    }

    fn english() -> OriginalLanguage {
        "en".parse().expect("valid code")
    }

    fn text(note: Option<&str>) -> QuoteTranslation {
        QuoteTranslation::new(
            "A complex system that works…",
            "John Gall",
            Some("Systemantics"),
            Some("1975"),
            note,
        )
        .expect("valid translation")
    }

    #[test]
    fn keeps_the_original_and_its_translations() {
        let quote = Quote::new(
            slug(),
            english(),
            [
                (Language::English, text(None)),
                (Language::French, text(Some("traduit de l'anglais"))),
            ],
        )
        .expect("valid quote");

        assert_eq!(
            quote
                .translation(Language::French)
                .and_then(QuoteTranslation::translation_note),
            Some("traduit de l'anglais")
        );
        assert_eq!(quote.translations().count(), 2);
    }

    #[test]
    fn a_translation_must_say_so() {
        assert_eq!(
            Quote::new(slug(), english(), [(Language::French, text(None))]),
            Err(ValidationError::MissingTranslationNote {
                language: Language::French
            })
        );
    }

    #[test]
    fn the_original_takes_no_translation_note() {
        assert_eq!(
            Quote::new(
                slug(),
                english(),
                [(Language::English, text(Some("by me")))]
            ),
            Err(ValidationError::UnexpectedTranslationNote {
                language: Language::English
            })
        );
    }

    #[test]
    fn rejects_a_quote_without_text_or_with_a_language_twice() {
        assert_eq!(
            Quote::new(slug(), english(), []),
            Err(ValidationError::NoTranslation)
        );
        assert_eq!(
            Quote::new(
                slug(),
                english(),
                [
                    (Language::English, text(None)),
                    (Language::English, text(None))
                ]
            ),
            Err(ValidationError::DuplicateTranslation {
                language: Language::English
            })
        );
    }

    #[test]
    fn blank_optional_fields_are_absent() {
        let translation = QuoteTranslation::new(" Know thyself. ", "Delphi", Some(" "), None, None)
            .expect("valid translation");

        assert_eq!(translation.text(), "Know thyself.");
        assert_eq!(translation.work(), None);
    }

    #[test]
    fn validates_slugs_and_language_codes() {
        assert!("boileau-art-poetique-1674".parse::<QuoteSlug>().is_ok());

        for invalid in ["", "-a", "a-", "a--b", "Saint", "café"] {
            assert!(invalid.parse::<QuoteSlug>().is_err(), "{invalid}");
        }

        assert!("grc".parse::<OriginalLanguage>().is_ok());

        for invalid in ["f", "fren", "FR", "f1"] {
            assert!(invalid.parse::<OriginalLanguage>().is_err(), "{invalid}");
        }
    }
}
