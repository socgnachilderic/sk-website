use std::collections::BTreeMap;

use sk_kernel::{Language, Slug};

use crate::ValidationError;
use crate::error::{every_language, non_empty};

/// A heading under which skills are listed: « Backend & API », « Langues ».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillGroup {
    slug: Slug,
    names: BTreeMap<Language, String>,
}

impl SkillGroup {
    /// # Errors
    ///
    /// When a language has no name, or a blank one.
    pub fn new(slug: Slug, names: &BTreeMap<Language, String>) -> Result<Self, ValidationError> {
        every_language(slug.as_str(), names)?;
        let names = names
            .iter()
            .map(|(language, name)| Ok((*language, non_empty("group name", name)?)))
            .collect::<Result<_, ValidationError>>()?;
        Ok(Self { slug, names })
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    /// # Panics
    ///
    /// Never: [`SkillGroup::new`] requires a name in every language.
    pub fn name(&self, language: Language) -> &str {
        self.names
            .get(&language)
            .expect("a group has a name in every language")
    }

    pub fn names(&self) -> &BTreeMap<Language, String> {
        &self.names
    }
}
