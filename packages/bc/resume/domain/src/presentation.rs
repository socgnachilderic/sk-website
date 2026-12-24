use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use sk_kernel::{Language, Place, Shelf, ShelfError, Slug};
use uuid::Uuid;

use crate::ValidationError;
use crate::error::{non_empty, optional};

/// Names a presentation, in the administration's addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PresentationId(Uuid);

impl PresentationId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for PresentationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for PresentationId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// What a presentation shows: an item of the catalogue, or a project of the
/// portfolio, by slug.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    Item(Slug),
    Project(Slug),
}

impl Subject {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Item(_) => "item",
            Self::Project(_) => "project",
        }
    }

    pub fn slug(&self) -> &Slug {
        match self {
            Self::Item(slug) | Self::Project(slug) => slug,
        }
    }

    /// # Errors
    ///
    /// [`ValidationError::UnknownSubject`] when `kind` is neither `item`
    /// nor `project`.
    pub fn new(kind: &str, slug: Slug) -> Result<Self, ValidationError> {
        match kind {
            "item" => Ok(Self::Item(slug)),
            "project" => Ok(Self::Project(slug)),
            _ => Err(ValidationError::UnknownSubject {
                value: kind.to_owned(),
            }),
        }
    }
}

/// How a chosen subject is told for the position aimed at: as in the
/// catalogue, from one of its angles, or in words written for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Telling {
    AsCatalogued,
    /// An angle of a catalogue item.
    Angle(Slug),
    /// Replaces the summary and highlights of an item, the tagline of a
    /// project.
    OwnText(String),
}

/// A subject chosen for a presentation, and how it is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    subject: Subject,
    telling: Telling,
}

impl Selection {
    /// # Errors
    ///
    /// [`ValidationError::AngleOfProject`] when a project is told from an
    /// angle (only catalogue items have them), [`ValidationError::Empty`]
    /// for a blank own text.
    pub fn new(subject: Subject, telling: Telling) -> Result<Self, ValidationError> {
        let telling = match telling {
            Telling::Angle(_) if matches!(subject, Subject::Project(_)) => {
                return Err(ValidationError::AngleOfProject {
                    slug: subject.slug().to_string(),
                });
            }
            Telling::OwnText(text) => Telling::OwnText(non_empty("own text", &text)?),
            telling => telling,
        };

        Ok(Self { subject, telling })
    }

    pub fn subject(&self) -> &Subject {
        &self.subject
    }

    pub fn telling(&self) -> &Telling {
        &self.telling
    }
}

/// A selection of the catalogue and the portfolio, ordered and told for one
/// application: what a recruiter receives. The owner prepares it here; once
/// sent, a frozen copy is what the recruiter reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presentation {
    id: PresentationId,
    language: Language,
    title: String,
    hook: Option<String>,
    selections: Vec<Selection>,
    shelf: Shelf,
}

impl Presentation {
    /// # Errors
    ///
    /// [`ValidationError::Empty`] for a blank title,
    /// [`ValidationError::DuplicateSubject`] when a subject is chosen twice.
    pub fn new(
        id: PresentationId,
        language: Language,
        title: &str,
        hook: Option<&str>,
        selections: Vec<Selection>,
    ) -> Result<Self, ValidationError> {
        let mut seen = BTreeSet::new();

        for selection in &selections {
            if !seen.insert(selection.subject()) {
                return Err(ValidationError::DuplicateSubject {
                    slug: selection.subject().slug().to_string(),
                });
            }
        }

        Ok(Self {
            id,
            language,
            title: non_empty("title", title)?,
            hook: optional(hook),
            selections,
            shelf: Shelf::default(),
        })
    }

    /// The same presentation, put where it stands: storage says, or the
    /// one it replaces.
    #[must_use]
    pub fn shelved(mut self, standing: Shelf) -> Self {
        self.shelf = standing;
        self
    }

    /// Whether it is in use, archived or in the trash.
    pub fn shelf(&self) -> Shelf {
        self.shelf
    }

    /// Puts it away once its application is over.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is in the trash.
    pub fn archive(&mut self, at: DateTime<Utc>) -> Result<(), ValidationError> {
        Ok(self.shelf.archive(at)?)
    }

    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is in the trash.
    pub fn unarchive(&mut self) -> Result<(), ValidationError> {
        Ok(self.shelf.unarchive()?)
    }

    pub fn trash(&mut self, at: DateTime<Utc>) {
        self.shelf.trash(at);
    }

    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is not in the trash.
    pub fn take_out_of_trash(&mut self) -> Result<(), ValidationError> {
        Ok(self.shelf.take_out()?)
    }

    /// Whether it may change or be sent: not while it is in the trash.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Shelf`] when it is in the trash.
    pub fn check_usable(&self) -> Result<(), ValidationError> {
        match self.shelf.place() {
            Place::Trashed => Err(ShelfError::InTrash.into()),
            _ => Ok(()),
        }
    }

    /// A copy under a new identifier and title, to prepare a close
    /// application.
    ///
    /// # Errors
    ///
    /// [`ValidationError::Empty`] for a blank title.
    pub fn duplicate(&self, id: PresentationId, title: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            id,
            title: non_empty("title", title)?,
            shelf: Shelf::default(),
            ..self.clone()
        })
    }

    pub fn id(&self) -> PresentationId {
        self.id
    }

    /// The language the recruiter reads it in.
    pub fn language(&self) -> Language {
        self.language
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// The opening words, written for the position.
    pub fn hook(&self) -> Option<&str> {
        self.hook.as_deref()
    }

    /// In the order the recruiter reads them.
    pub fn selections(&self) -> &[Selection] {
        &self.selections
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slug(value: &str) -> Slug {
        value.parse().expect("valid slug")
    }

    #[test]
    fn a_project_has_no_angle() {
        let told = Selection::new(
            Subject::Project(slug("maduka")),
            Telling::Angle(slug("backend")),
        );

        assert!(matches!(told, Err(ValidationError::AngleOfProject { .. })));
    }

    #[test]
    fn an_own_text_is_trimmed_and_never_blank() {
        let told = Selection::new(
            Subject::Item(slug("itech")),
            Telling::OwnText("  Led the migration.  ".to_owned()),
        )
        .expect("valid selection");

        assert_eq!(
            told.telling(),
            &Telling::OwnText("Led the migration.".to_owned())
        );
        assert!(
            Selection::new(
                Subject::Item(slug("itech")),
                Telling::OwnText(" ".to_owned())
            )
            .is_err()
        );
    }

    #[test]
    fn a_subject_is_chosen_once() {
        let twice = vec![
            Selection::new(Subject::Item(slug("itech")), Telling::AsCatalogued)
                .expect("valid selection"),
            Selection::new(
                Subject::Item(slug("itech")),
                Telling::Angle(slug("backend")),
            )
            .expect("valid selection"),
        ];

        let presentation = Presentation::new(
            PresentationId::generate(),
            Language::French,
            "Backend at Acme",
            None,
            twice,
        );

        assert!(matches!(
            presentation,
            Err(ValidationError::DuplicateSubject { .. })
        ));
    }

    #[test]
    fn a_duplicate_keeps_everything_but_its_name() {
        let original = Presentation::new(
            PresentationId::generate(),
            Language::English,
            "Backend at Acme",
            Some("Hello"),
            vec![
                Selection::new(Subject::Project(slug("maduka")), Telling::AsCatalogued)
                    .expect("valid selection"),
            ],
        )
        .expect("valid presentation");

        let copy = original
            .duplicate(PresentationId::generate(), "Backend at Globex")
            .expect("valid copy");

        assert_ne!(copy.id(), original.id());
        assert_eq!(copy.title(), "Backend at Globex");
        assert_eq!(copy.hook(), Some("Hello"));
        assert_eq!(copy.selections(), original.selections());
    }
}
