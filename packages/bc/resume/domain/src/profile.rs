use std::collections::BTreeMap;

use sk_kernel::Language;

use crate::ValidationError;
use crate::error::{every_language, non_empty, optional};

/// How the owner presents themselves in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileText {
    title: String,
    tagline: String,
    summary: String,
    location: Option<String>,
    highlights: Vec<String>,
}

impl ProfileText {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the title, the tagline, the summary or
    /// a highlight is blank.
    pub fn new(
        title: &str,
        tagline: &str,
        summary: &str,
        location: Option<&str>,
        highlights: &[String],
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            title: non_empty("title", title)?,
            tagline: non_empty("tagline", tagline)?,
            summary: non_empty("summary", summary)?,
            location: optional(location),
            highlights: highlights
                .iter()
                .map(|highlight| non_empty("highlight", highlight))
                .collect::<Result<_, _>>()?,
        })
    }

    /// The job title: « Ingénieur logiciel et architecte ».
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The fields covered, in a line.
    pub fn tagline(&self) -> &str {
        &self.tagline
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub fn location(&self) -> Option<&str> {
        self.location.as_deref()
    }

    /// Key achievements, in order.
    pub fn highlights(&self) -> &[String] {
        &self.highlights
    }
}

/// The owner's professional profile: the head of the résumé, and the title
/// shown beside their name on every page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerProfile {
    texts: BTreeMap<Language, ProfileText>,
}

impl OwnerProfile {
    /// # Errors
    ///
    /// [`ValidationError::MissingTranslation`] when a language of the site
    /// has no text.
    pub fn new(texts: BTreeMap<Language, ProfileText>) -> Result<Self, ValidationError> {
        every_language("the profile", &texts)?;
        Ok(Self { texts })
    }

    /// # Panics
    ///
    /// Never: [`OwnerProfile::new`] requires a text in every language.
    pub fn text(&self, language: Language) -> &ProfileText {
        self.texts
            .get(&language)
            .expect("a profile has a text in every language")
    }

    pub fn texts(&self) -> &BTreeMap<Language, ProfileText> {
        &self.texts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text() -> ProfileText {
        ProfileText::new(
            "Software engineer",
            "Business applications",
            "Five years of experience.",
            Some(" Yaoundé "),
            &["Payments".to_owned()],
        )
        .expect("a text")
    }

    #[test]
    fn a_profile_speaks_every_language() {
        let only_english = BTreeMap::from([(Language::English, text())]);
        assert!(OwnerProfile::new(only_english).is_err());

        let both = Language::ALL
            .into_iter()
            .map(|language| (language, text()))
            .collect();
        let profile = OwnerProfile::new(both).expect("a profile");
        assert_eq!(profile.text(Language::French).location(), Some("Yaoundé"));
    }

    #[test]
    fn a_blank_highlight_is_refused() {
        let blank = ProfileText::new("Title", "Line", "Summary", None, &["  ".to_owned()]);
        assert!(blank.is_err());
    }
}
