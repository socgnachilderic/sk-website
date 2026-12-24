use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use sk_kernel::{Language, Period, Slug};

use crate::ValidationError;
use crate::error::{every_language, non_empty, optional};

/// What a catalogue item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemKind {
    Experience,
    Education,
    Skill,
    Certification,
}

impl ItemKind {
    pub const ALL: [Self; 4] = [
        Self::Experience,
        Self::Education,
        Self::Skill,
        Self::Certification,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Experience => "experience",
            Self::Education => "education",
            Self::Skill => "skill",
            Self::Certification => "certification",
        }
    }
}

impl FromStr for ItemKind {
    type Err = ValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.code() == value)
            .ok_or_else(|| ValidationError::UnknownKind {
                value: value.to_owned(),
            })
    }
}

impl fmt::Display for ItemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// An item in one language. The title is the role of an experience, the
/// degree of a course, the name of a skill or of a certification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemText {
    title: String,
    subtitle: Option<String>,
    place: Option<String>,
    summary: Option<String>,
    highlights: Vec<String>,
}

impl ItemText {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when the title or a highlight is blank.
    pub fn new(
        title: &str,
        subtitle: Option<&str>,
        place: Option<&str>,
        summary: Option<&str>,
        highlights: &[String],
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            title: non_empty("title", title)?,
            subtitle: optional(subtitle),
            place: optional(place),
            summary: optional(summary),
            highlights: highlights
                .iter()
                .map(|highlight| non_empty("highlight", highlight))
                .collect::<Result<_, _>>()?,
        })
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// A second line: the field of a role, the option of a degree.
    pub fn subtitle(&self) -> Option<&str> {
        self.subtitle.as_deref()
    }

    /// Where: « Yaoundé, Cameroun ».
    pub fn place(&self) -> Option<&str> {
        self.place.as_deref()
    }

    /// A sentence; for a skill, the level (« natif », « B1 »).
    pub fn summary(&self) -> Option<&str> {
        self.summary.as_deref()
    }

    pub fn highlights(&self) -> &[String] {
        &self.highlights
    }
}

/// Another way to tell an item in one language, for a kind of position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AngleText {
    summary: Option<String>,
    highlights: Vec<String>,
}

impl AngleText {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] when a highlight is blank, or when the
    /// text says nothing at all.
    pub fn new(summary: Option<&str>, highlights: &[String]) -> Result<Self, ValidationError> {
        let text = Self {
            summary: optional(summary),
            highlights: highlights
                .iter()
                .map(|highlight| non_empty("highlight", highlight))
                .collect::<Result<_, _>>()?,
        };

        if text.summary.is_none() && text.highlights.is_empty() {
            return Err(ValidationError::Empty { field: "angle" });
        }

        Ok(text)
    }

    pub fn summary(&self) -> Option<&str> {
        self.summary.as_deref()
    }

    pub fn highlights(&self) -> &[String] {
        &self.highlights
    }
}

/// One item told for a kind of position (backend, DevOps, leadership…): the
/// experience is entered once, its descriptions vary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Angle {
    name: Slug,
    texts: BTreeMap<Language, AngleText>,
}

impl Angle {
    /// # Errors
    ///
    /// [`ValidationError::MissingTranslation`] when a language has no text.
    pub fn new(name: Slug, texts: BTreeMap<Language, AngleText>) -> Result<Self, ValidationError> {
        every_language(name.as_str(), &texts)?;
        Ok(Self { name, texts })
    }

    pub fn name(&self) -> &Slug {
        &self.name
    }

    /// # Panics
    ///
    /// Never: [`Angle::new`] requires a text in every language.
    pub fn text(&self, language: Language) -> &AngleText {
        self.texts
            .get(&language)
            .expect("an angle has a text in every language")
    }
}

/// What an item is attached to, besides its texts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItemFacts {
    /// The employer, the school or the issuer.
    pub organisation: Option<String>,
    /// When; a certification's period starts on its date of issue.
    pub period: Option<Period>,
    /// The heading of a skill.
    pub group: Option<Slug>,
    /// Technologies used (an experience) or named (a skill: one at most),
    /// by the slugs of the portfolio's technologies.
    pub technologies: Vec<Slug>,
    /// A page about it: the school, the credential.
    pub link: Option<String>,
}

/// An entry of the owner's catalogue, entered once and reused by the public
/// résumé and every presentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueItem {
    slug: Slug,
    kind: ItemKind,
    facts: ItemFacts,
    texts: BTreeMap<Language, ItemText>,
    angles: Vec<Angle>,
}

impl CatalogueItem {
    /// # Errors
    ///
    /// When the facts do not fit the kind (an experience without an
    /// organisation or a period, a skill without a group or with a period…),
    /// when a language has no text, or when an angle or a technology comes
    /// twice.
    pub fn new(
        slug: Slug,
        kind: ItemKind,
        facts: ItemFacts,
        texts: BTreeMap<Language, ItemText>,
        angles: Vec<Angle>,
    ) -> Result<Self, ValidationError> {
        let facts = ItemFacts {
            organisation: optional(facts.organisation.as_deref()),
            ..facts
        };
        check_facts(&slug, kind, &facts)?;
        every_language(slug.as_str(), &texts)?;
        let mut names = BTreeSet::new();

        for angle in &angles {
            if !names.insert(angle.name()) {
                return Err(ValidationError::DuplicateAngle {
                    name: angle.name().to_string(),
                });
            }
        }

        Ok(Self {
            slug,
            kind,
            facts,
            texts,
            angles,
        })
    }

    pub fn slug(&self) -> &Slug {
        &self.slug
    }

    pub fn kind(&self) -> ItemKind {
        self.kind
    }

    pub fn facts(&self) -> &ItemFacts {
        &self.facts
    }

    /// # Panics
    ///
    /// Never: [`CatalogueItem::new`] requires a text in every language.
    pub fn text(&self, language: Language) -> &ItemText {
        self.texts
            .get(&language)
            .expect("an item has a text in every language")
    }

    pub fn texts(&self) -> &BTreeMap<Language, ItemText> {
        &self.texts
    }

    pub fn angles(&self) -> &[Angle] {
        &self.angles
    }

    pub fn angle(&self, name: &Slug) -> Option<&Angle> {
        self.angles.iter().find(|angle| angle.name() == name)
    }
}

fn check_facts(slug: &Slug, kind: ItemKind, facts: &ItemFacts) -> Result<(), ValidationError> {
    let missing = |what| ValidationError::Missing {
        kind: kind.code(),
        slug: slug.to_string(),
        what,
    };
    let unexpected = |what| ValidationError::Unexpected {
        kind: kind.code(),
        slug: slug.to_string(),
        what,
    };

    match kind {
        ItemKind::Experience | ItemKind::Education | ItemKind::Certification => {
            if facts.organisation.is_none() {
                return Err(missing("an organisation"));
            }

            if facts.period.is_none() {
                return Err(missing("a period"));
            }

            if facts.group.is_some() {
                return Err(unexpected("group"));
            }
        }
        ItemKind::Skill => {
            if facts.group.is_none() {
                return Err(missing("a group"));
            }

            if facts.period.is_some() {
                return Err(unexpected("period"));
            }

            if facts.technologies.len() > 1 {
                return Err(ValidationError::SkillTechnologies {
                    slug: slug.to_string(),
                });
            }
        }
    }

    let mut seen = BTreeSet::new();

    for technology in &facts.technologies {
        if !seen.insert(technology) {
            return Err(ValidationError::DuplicateTechnology {
                slug: technology.to_string(),
            });
        }
    }

    if let Some(link) = &facts.link
        && !(link.starts_with("https://") || link.starts_with("http://"))
    {
        return Err(ValidationError::InvalidLink { href: link.clone() });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slug(value: &str) -> Slug {
        value.parse().expect("a slug")
    }

    fn texts(title: &str) -> BTreeMap<Language, ItemText> {
        Language::ALL
            .into_iter()
            .map(|language| {
                let text = ItemText::new(title, None, None, None, &[]).expect("a text");
                (language, text)
            })
            .collect()
    }

    fn period() -> Period {
        Period::new("2022-12".parse().expect("a month"), None).expect("a period")
    }

    fn experience(facts: ItemFacts) -> Result<CatalogueItem, ValidationError> {
        CatalogueItem::new(
            slug("lead"),
            ItemKind::Experience,
            facts,
            texts("Lead"),
            vec![],
        )
    }

    #[test]
    fn an_experience_has_an_organisation_and_a_period() {
        let complete = ItemFacts {
            organisation: Some("Nzhinusoft".to_owned()),
            period: Some(period()),
            ..ItemFacts::default()
        };
        assert!(experience(complete.clone()).is_ok());
        assert!(
            experience(ItemFacts {
                organisation: Some("  ".to_owned()),
                ..complete.clone()
            })
            .is_err()
        );
        assert!(
            experience(ItemFacts {
                period: None,
                ..complete
            })
            .is_err()
        );
    }

    #[test]
    fn a_skill_has_a_group_and_one_technology_at_most() {
        let skill =
            |facts| CatalogueItem::new(slug("rust"), ItemKind::Skill, facts, texts("Rust"), vec![]);
        let grouped = ItemFacts {
            group: Some(slug("backend")),
            technologies: vec![slug("rust")],
            ..ItemFacts::default()
        };
        assert!(skill(grouped.clone()).is_ok());
        assert!(
            skill(ItemFacts {
                group: None,
                ..grouped.clone()
            })
            .is_err()
        );
        assert!(
            skill(ItemFacts {
                period: Some(period()),
                ..grouped.clone()
            })
            .is_err()
        );
        assert!(
            skill(ItemFacts {
                technologies: vec![slug("rust"), slug("axum")],
                ..grouped
            })
            .is_err()
        );
    }

    #[test]
    fn an_item_tells_each_angle_once_in_every_language() {
        let text = AngleText::new(Some("Backend first."), &[]).expect("a text");
        let angle = |name: &str| {
            let texts = Language::ALL
                .into_iter()
                .map(|language| (language, text.clone()))
                .collect();
            Angle::new(slug(name), texts).expect("an angle")
        };
        let facts = ItemFacts {
            organisation: Some("Applite".to_owned()),
            period: Some(period()),
            ..ItemFacts::default()
        };
        let item = CatalogueItem::new(
            slug("applite"),
            ItemKind::Experience,
            facts.clone(),
            texts("Engineer"),
            vec![angle("backend"), angle("devops")],
        )
        .expect("an item");
        assert_eq!(
            item.angle(&slug("devops"))
                .map(|angle| angle.text(Language::French).summary()),
            Some(Some("Backend first."))
        );

        let twice = CatalogueItem::new(
            slug("applite"),
            ItemKind::Experience,
            facts,
            texts("Engineer"),
            vec![angle("backend"), angle("backend")],
        );
        assert!(twice.is_err());
        assert!(Angle::new(slug("solo"), BTreeMap::from([(Language::French, text)])).is_err());
        assert!(AngleText::new(Some(" "), &[]).is_err());
    }

    #[test]
    fn a_link_is_a_web_address() {
        let facts = ItemFacts {
            organisation: Some("UTT".to_owned()),
            period: Some(period()),
            link: Some("javascript:alert(1)".to_owned()),
            ..ItemFacts::default()
        };
        let course =
            CatalogueItem::new(slug("utt"), ItemKind::Education, facts, texts("DU"), vec![]);
        assert!(course.is_err());
    }

    #[test]
    fn kinds_read_their_codes() {
        for kind in ItemKind::ALL {
            assert_eq!(kind.code().parse::<ItemKind>(), Ok(kind));
        }

        assert!("job".parse::<ItemKind>().is_err());
    }
}
