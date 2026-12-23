use chrono::{DateTime, Utc};
use resume_domain::{Presentation, Selection, Telling};
use sk_kernel::{Language, Place};

/// A subject chosen for a presentation and how it is told: as catalogued
/// when neither `angle` nor `own_text` is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionDto {
    /// `item` or `project`.
    pub subject: String,
    pub slug: String,
    pub angle: Option<String>,
    pub own_text: Option<String>,
}

impl From<&Selection> for SelectionDto {
    fn from(selection: &Selection) -> Self {
        let (angle, own_text) = match selection.telling() {
            Telling::AsCatalogued => (None, None),
            Telling::Angle(angle) => (Some(angle.to_string()), None),
            Telling::OwnText(text) => (None, Some(text.clone())),
        };

        Self {
            subject: selection.subject().kind().to_owned(),
            slug: selection.subject().slug().to_string(),
            angle,
            own_text,
        }
    }
}

/// A presentation as the owner edits it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentationDto {
    pub id: String,
    pub language: Language,
    pub title: String,
    pub hook: Option<String>,
    /// In their order.
    pub selections: Vec<SelectionDto>,
    /// Whether it is in use, archived or in the trash.
    pub place: Place,
    /// When the trash deletes it, while it is there.
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<&Presentation> for PresentationDto {
    fn from(presentation: &Presentation) -> Self {
        Self {
            id: presentation.id().to_string(),
            language: presentation.language(),
            title: presentation.title().to_owned(),
            hook: presentation.hook().map(str::to_owned),
            selections: presentation
                .selections()
                .iter()
                .map(SelectionDto::from)
                .collect(),
            place: presentation.shelf().place(),
            deleted_at: presentation.shelf().deleted_at(),
        }
    }
}

/// Something the owner can choose, in one language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceDto {
    /// `item` or `project`.
    pub subject: &'static str,
    pub slug: String,
    /// The kind of item (`experience`, `education`, `skill`,
    /// `certification`), or `project`.
    pub kind: &'static str,
    pub title: String,
    /// The organisation of an item, the tagline of a project.
    pub detail: Option<String>,
    /// The angles an item is told from; none for a project.
    pub angles: Vec<String>,
}

/// Everything a presentation can be made of, in one language: the
/// catalogue's items in its order, then the published projects.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ComposerDto {
    pub choices: Vec<ChoiceDto>,
}
