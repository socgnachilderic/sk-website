use std::collections::BTreeMap;

use sk_kernel::{Language, Slug};

use crate::ValidationError;
use crate::error::bounded;

/// A theme articles are filed under, named in every language. Its slug stays
/// the same in both, so a reader's filter survives a change of language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    slug: Slug,
    names: BTreeMap<Language, String>,
}

impl Topic {
    /// The longest name, in characters.
    pub const NAME_MAX: usize = 40;

    /// # Errors
    ///
    /// [`ValidationError::MissingName`] unless every language has a name,
    /// and the errors of an empty or too long name.
    pub fn new(
        slug: Slug,
        names: impl IntoIterator<Item = (Language, String)>,
    ) -> Result<Self, ValidationError> {
        let mut checked = BTreeMap::new();

        for (language, name) in names {
            checked.insert(language, bounded("topic name", &name, Self::NAME_MAX)?);
        }

        if let Some(language) = Language::ALL
            .into_iter()
            .find(|language| !checked.contains_key(language))
        {
            return Err(ValidationError::MissingName { language });
        }

        Ok(Self {
            slug,
            names: checked,
        })
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    pub fn name(&self, language: Language) -> &str {
        self.names
            .get(&language)
            .map_or_else(|| self.slug.as_str(), String::as_str)
    }

    pub fn names(&self) -> impl Iterator<Item = (Language, &str)> {
        self.names
            .iter()
            .map(|(language, name)| (*language, name.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slug(value: &str) -> Slug {
        value.parse().expect("a slug")
    }

    #[test]
    fn a_topic_is_named_in_every_language() {
        let topic = Topic::new(
            slug("architecture"),
            [
                (Language::French, " Architecture ".to_owned()),
                (Language::English, "Architecture".to_owned()),
            ],
        )
        .expect("a topic");

        assert_eq!(topic.name(Language::French), "Architecture");
        assert_eq!(
            Topic::new(slug("rust"), [(Language::French, "Rust".to_owned())]),
            Err(ValidationError::MissingName {
                language: Language::English
            })
        );
    }

    #[test]
    fn a_name_is_short() {
        let long = "x".repeat(Topic::NAME_MAX + 1);
        assert!(
            Topic::new(
                slug("long"),
                [(Language::French, long.clone()), (Language::English, long)]
            )
            .is_err()
        );
    }
}
