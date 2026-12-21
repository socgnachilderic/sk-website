use serde::{Deserialize, Serialize};

use crate::features::shelf::ShelfPlace;
use crate::shared::i18n::Moment;

/// How a chosen subject is told, as the editor offers it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Telling {
    AsCatalogued,
    Angle(String),
    OwnText(String),
}

/// A subject chosen for a presentation: `item` or `project`, by slug.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SelectionView {
    pub(crate) subject: String,
    pub(crate) slug: String,
    pub(crate) telling: Telling,
}

/// A presentation as the owner edits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PresentationView {
    pub(crate) id: String,
    /// `fr` or `en`.
    pub(crate) language: String,
    pub(crate) title: String,
    pub(crate) hook: Option<String>,
    pub(crate) selections: Vec<SelectionView>,
    /// In use, archived or in the trash.
    pub(crate) place: ShelfPlace,
    /// When the trash deletes it, while it is there.
    pub(crate) deleted_at: Option<Moment>,
}

/// Something the owner can choose, in the presentation's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ChoiceView {
    pub(crate) subject: String,
    pub(crate) slug: String,
    /// `experience`, `education`, `skill`, `certification` or `project`.
    pub(crate) kind: String,
    pub(crate) title: String,
    pub(crate) detail: Option<String>,
    pub(crate) angles: Vec<String>,
}

impl ChoiceView {
    /// Whether `selection` names this choice.
    pub(crate) fn is(&self, selection: &SelectionView) -> bool {
        self.subject == selection.subject && self.slug == selection.slug
    }
}

/// A presentation and everything it can be made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EditorView {
    pub(crate) presentation: PresentationView,
    pub(crate) choices: Vec<ChoiceView>,
}

#[cfg(feature = "ssr")]
mod convert {
    use resume_application::presentation::{ChoiceDto, PresentationDto, SelectionDto};

    use super::{ChoiceView, PresentationView, SelectionView, Telling};

    impl From<SelectionDto> for SelectionView {
        fn from(dto: SelectionDto) -> Self {
            let telling = match (dto.angle, dto.own_text) {
                (Some(angle), _) => Telling::Angle(angle),
                (None, Some(text)) => Telling::OwnText(text),
                (None, None) => Telling::AsCatalogued,
            };
            Self {
                subject: dto.subject,
                slug: dto.slug,
                telling,
            }
        }
    }

    impl From<SelectionView> for SelectionDto {
        fn from(view: SelectionView) -> Self {
            let (angle, own_text) = match view.telling {
                Telling::AsCatalogued => (None, None),
                Telling::Angle(angle) => (Some(angle), None),
                Telling::OwnText(text) => (None, Some(text)),
            };
            Self {
                subject: view.subject,
                slug: view.slug,
                angle,
                own_text,
            }
        }
    }

    impl From<PresentationDto> for PresentationView {
        fn from(dto: PresentationDto) -> Self {
            Self {
                id: dto.id,
                language: dto.language.code().to_owned(),
                title: dto.title,
                hook: dto.hook,
                selections: dto
                    .selections
                    .into_iter()
                    .map(SelectionView::from)
                    .collect(),
                place: dto.place.into(),
                deleted_at: dto.deleted_at.map(Into::into),
            }
        }
    }

    impl From<ChoiceDto> for ChoiceView {
        fn from(dto: ChoiceDto) -> Self {
            Self {
                subject: dto.subject.to_owned(),
                slug: dto.slug,
                kind: dto.kind.to_owned(),
                title: dto.title,
                detail: dto.detail,
                angles: dto.angles,
            }
        }
    }
}
