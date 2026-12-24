use resume_domain::{CatalogueItem, ProfileText};
use sk_kernel::{Language, Slug};

/// The profile in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileTextDto {
    pub language: Language,
    pub title: String,
    pub tagline: String,
    pub summary: String,
    pub location: Option<String>,
    pub highlights: Vec<String>,
}

impl ProfileTextDto {
    pub(crate) fn new(language: Language, text: &ProfileText) -> Self {
        Self {
            language,
            title: text.title().to_owned(),
            tagline: text.tagline().to_owned(),
            summary: text.summary().to_owned(),
            location: text.location().map(str::to_owned),
            highlights: text.highlights().to_vec(),
        }
    }
}

/// An experience, a course or a certification, in one language and told
/// from one angle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryDto {
    pub slug: String,
    pub organisation: Option<String>,
    /// `YYYY-MM`.
    pub started: Option<String>,
    /// `YYYY-MM`; `None` while it goes on.
    pub ended: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub place: Option<String>,
    pub summary: Option<String>,
    pub highlights: Vec<String>,
    /// Slugs of the portfolio's technologies.
    pub technologies: Vec<String>,
    pub link: Option<String>,
}

impl EntryDto {
    /// The item in `language`; an `angle` it is told from replaces its
    /// summary and highlights.
    pub(crate) fn new(item: &CatalogueItem, language: Language, angle: Option<&Slug>) -> Self {
        let text = item.text(language);
        let told = angle
            .and_then(|angle| item.angle(angle))
            .map(|angle| angle.text(language));

        let (summary, highlights) = match told {
            Some(told) => (told.summary(), told.highlights()),
            None => (text.summary(), text.highlights()),
        };

        let facts = item.facts();
        Self {
            slug: item.slug().to_string(),
            organisation: facts.organisation.clone(),
            started: facts.period.map(|period| period.start().to_string()),
            ended: facts
                .period
                .and_then(sk_kernel::Period::end)
                .map(|end| end.to_string()),
            title: text.title().to_owned(),
            subtitle: text.subtitle().map(str::to_owned),
            place: text.place().map(str::to_owned),
            summary: summary.map(str::to_owned),
            highlights: highlights.to_vec(),
            technologies: facts.technologies.iter().map(ToString::to_string).collect(),
            link: facts.link.clone(),
        }
    }
}

/// A skill, and the technology it leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDto {
    pub slug: String,
    pub name: String,
    /// The level, when said: « natif », « B1 ».
    pub level: Option<String>,
    pub technology: Option<String>,
}

/// A heading of skills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillGroupDto {
    pub slug: String,
    pub name: String,
    pub skills: Vec<SkillDto>,
}

/// The public résumé in one language.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResumeDto {
    /// `None` until a profile is imported.
    pub profile: Option<ProfileTextDto>,
    /// Newest first, like the other lists of entries.
    pub experiences: Vec<EntryDto>,
    pub education: Vec<EntryDto>,
    pub certifications: Vec<EntryDto>,
    /// Groups in their order, without the empty ones.
    pub skill_groups: Vec<SkillGroupDto>,
    /// Every angle an item is told from, sorted.
    pub angles: Vec<String>,
}
