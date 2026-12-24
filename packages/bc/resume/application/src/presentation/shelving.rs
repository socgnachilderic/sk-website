//! Putting presentations away once their application is over: the archive
//! keeps them out of the way, the trash keeps them [`Shelf::TRASH_DAYS`]
//! days before deleting them for good. What was sent from a presentation
//! stays readable whatever becomes of it. Each move answers the title.

use chrono::{DateTime, Utc};
use resume_domain::{CatalogueRepository, Presentation, PresentationRepository};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Place, Shelf, Subject};

use super::compose::parse_id;
use super::{PresentationCommandHandler, ProjectDirectory};
use crate::ResumeError;

/// A move on the shelf of one presentation, for the owner.
macro_rules! moves {
    ($($(#[$doc:meta])* $command:ident => $action:literal),* $(,)?) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone)]
        pub struct $command {
            pub actor: Actor,
            pub id: String,
        }

        impl Audited<String> for $command {
            fn audit(&self) -> AuditNote {
                AuditNote::new(&self.actor, $action, Subject::new(PRESENTATION, &self.id))
            }

            fn complete(note: &mut AuditNote, title: &String) {
                note.label.clone_from(title);
            }
        }
    )*};
}

/// The kind of thing the journal's lines are about.
const PRESENTATION: &str = "presentation";

moves! {
    /// Puts a presentation away, once its application is over.
    ArchivePresentation => "archived",
    /// Brings an archived presentation back among the others.
    UnarchivePresentation => "unarchived",
    /// Sends a presentation to the trash.
    TrashPresentation => "trashed",
    /// Takes a presentation out of the trash, back where it was.
    RestorePresentation => "restored",
    /// Deletes a presentation for good: only from the trash.
    DeletePresentation => "deleted",
}

/// Deletes for good every presentation in the trash; answers their titles.
#[derive(Debug, Clone)]
pub struct EmptyPresentationTrash {
    pub actor: Actor,
}

/// Deletes the presentations whose time in the trash is over at `now`; the
/// site runs it by itself.
#[derive(Debug, Clone)]
pub struct PurgePresentationTrash {
    pub now: DateTime<Utc>,
}

impl Audited<Vec<String>> for EmptyPresentationTrash {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "emptied", Subject::new(PRESENTATION, "trash"))
    }

    fn complete(note: &mut AuditNote, titles: &Vec<String>) {
        note.label = titles.join(" · ");
    }

    fn changed_nothing(titles: &Vec<String>) -> bool {
        titles.is_empty()
    }
}

impl Audited<Vec<String>> for PurgePresentationTrash {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &Actor::Visitor,
            "purged",
            Subject::new(PRESENTATION, "trash"),
        )
    }

    fn complete(note: &mut AuditNote, titles: &Vec<String>) {
        note.label = titles.join(" · ");
    }

    fn changed_nothing(titles: &Vec<String>) -> bool {
        titles.is_empty()
    }
}

impl<P, C, D> PresentationCommandHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    /// Moves a presentation on its shelf, for the owner; answers its title.
    async fn shelve(
        &self,
        actor: &Actor,
        id: &str,
        moved: impl FnOnce(&mut Presentation) -> Result<(), ResumeError>,
    ) -> Result<String, ResumeError> {
        actor.require(Grant::Owner)?;
        let mut presentation = self
            .presentations
            .find(parse_id(id)?)
            .await?
            .ok_or(ResumeError::PresentationNotFound)?;
        moved(&mut presentation)?;
        self.presentations.save(&presentation).await?;
        Ok(presentation.title().to_owned())
    }

    /// Deletes for good the presentations of the trash `due` picks.
    async fn purge(&self, due: impl Fn(&Shelf) -> bool) -> Result<Vec<String>, ResumeError> {
        let mut titles = Vec::new();

        for presentation in self.presentations.all().await? {
            if presentation.shelf().place() == Place::Trashed && due(&presentation.shelf()) {
                self.presentations.delete(presentation.id()).await?;
                titles.push(presentation.title().to_owned());
            }
        }

        Ok(titles)
    }
}

macro_rules! handled {
    ($($command:ident => |$presentation:ident| $moved:expr),* $(,)?) => {$(
        impl<P, C, D> CommandHandler<$command> for PresentationCommandHandler<P, C, D>
        where
            P: PresentationRepository,
            C: CatalogueRepository,
            D: ProjectDirectory,
        {
            type Output = String;
            type Error = ResumeError;

            async fn handle(&self, command: $command) -> Result<String, ResumeError> {
                self.shelve(&command.actor, &command.id, |$presentation| $moved)
                    .await
            }
        }
    )*};
}

handled! {
    ArchivePresentation => |presentation| Ok(presentation.archive(Utc::now())?),
    UnarchivePresentation => |presentation| Ok(presentation.unarchive()?),
    TrashPresentation => |presentation| {
        presentation.trash(Utc::now());
        Ok(())
    },
    RestorePresentation => |presentation| Ok(presentation.take_out_of_trash()?),
}

impl<P, C, D> CommandHandler<DeletePresentation> for PresentationCommandHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = String;
    type Error = ResumeError;

    async fn handle(&self, command: DeletePresentation) -> Result<String, ResumeError> {
        command.actor.require(Grant::Owner)?;
        let presentation = self
            .presentations
            .find(parse_id(&command.id)?)
            .await?
            .ok_or(ResumeError::PresentationNotFound)?;
        presentation
            .shelf()
            .check_deletable()
            .map_err(resume_domain::ValidationError::from)?;
        self.presentations.delete(presentation.id()).await?;
        Ok(presentation.title().to_owned())
    }
}

impl<P, C, D> CommandHandler<EmptyPresentationTrash> for PresentationCommandHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = Vec<String>;
    type Error = ResumeError;

    async fn handle(&self, command: EmptyPresentationTrash) -> Result<Vec<String>, ResumeError> {
        command.actor.require(Grant::Owner)?;
        self.purge(|_| true).await
    }
}

impl<P, C, D> CommandHandler<PurgePresentationTrash> for PresentationCommandHandler<P, C, D>
where
    P: PresentationRepository,
    C: CatalogueRepository,
    D: ProjectDirectory,
{
    type Output = Vec<String>;
    type Error = ResumeError;

    async fn handle(&self, command: PurgePresentationTrash) -> Result<Vec<String>, ResumeError> {
        self.purge(|shelf| shelf.is_due(command.now)).await
    }
}

impl Audited<super::PresentationDto> for super::SavePresentation {
    fn audit(&self) -> AuditNote {
        let action = if self.id.is_some() {
            "saved"
        } else {
            "created"
        };

        AuditNote::new(
            &self.actor,
            action,
            Subject::new(PRESENTATION, self.id.as_deref().unwrap_or_default()),
        )
        .labelled(&self.title)
    }

    fn complete(note: &mut AuditNote, saved: &super::PresentationDto) {
        note.subject.id.clone_from(&saved.id);
    }
}

impl Audited<super::PresentationDto> for super::DuplicatePresentation {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "duplicated",
            Subject::new(PRESENTATION, &self.id),
        )
        .labelled(&self.title)
    }

    fn complete(note: &mut AuditNote, copy: &super::PresentationDto) {
        note.subject.id.clone_from(&copy.id);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::Duration;
    use resume_domain::{PresentationId, Selection, Subject as Chosen, Telling};
    use sk_kernel::Language;

    use super::*;
    use crate::presentation::{SavePresentation, SelectionDto};
    use crate::testing::build::slug;
    use crate::testing::{FixedProjects, InMemoryCatalogue, InMemoryPresentations};

    fn owner() -> Actor {
        Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        }
    }

    type Handler =
        PresentationCommandHandler<InMemoryPresentations, InMemoryCatalogue, FixedProjects>;

    async fn world() -> (Handler, Arc<InMemoryPresentations>, String) {
        let presentations = Arc::new(InMemoryPresentations::default());
        let presentation = Presentation::new(
            PresentationId::generate(),
            Language::English,
            "Backend at Acme",
            None,
            vec![
                Selection::new(Chosen::Project(slug("maduka")), Telling::AsCatalogued)
                    .expect("a selection"),
            ],
        )
        .expect("a presentation");
        presentations.save(&presentation).await.expect("saved");
        let handler = PresentationCommandHandler::new(
            presentations.clone(),
            Arc::new(InMemoryCatalogue::default()),
            Arc::new(FixedProjects(vec!["maduka"])),
        );
        (handler, presentations, presentation.id().to_string())
    }

    fn saved(actor: Actor, id: &str) -> SavePresentation {
        SavePresentation {
            actor,
            id: Some(id.to_owned()),
            language: Language::English,
            title: "Backend at Acme, again".to_owned(),
            hook: None,
            selections: vec![SelectionDto {
                subject: "project".to_owned(),
                slug: "maduka".to_owned(),
                angle: None,
                own_text: None,
            }],
        }
    }

    #[tokio::test]
    async fn saving_an_archived_presentation_keeps_it_archived() {
        let (handler, presentations, id) = world().await;
        handler
            .handle(ArchivePresentation {
                actor: owner(),
                id: id.clone(),
            })
            .await
            .expect("archived");

        let dto = handler.handle(saved(owner(), &id)).await.expect("saved");

        assert_eq!(dto.place, Place::Archived);
        let stored = presentations
            .find(parse_id(&id).expect("an id"))
            .await
            .expect("read")
            .expect("found");
        assert_eq!(stored.shelf().place(), Place::Archived);
    }

    #[tokio::test]
    async fn a_presentation_in_the_trash_is_left_alone_then_deleted_on_time() {
        let (handler, presentations, id) = world().await;
        assert!(
            handler
                .handle(DeletePresentation {
                    actor: owner(),
                    id: id.clone(),
                })
                .await
                .is_err(),
            "only the trash deletes for good"
        );
        handler
            .handle(TrashPresentation {
                actor: owner(),
                id: id.clone(),
            })
            .await
            .expect("trashed");
        assert!(handler.handle(saved(owner(), &id)).await.is_err());

        let early = handler
            .handle(PurgePresentationTrash {
                now: Utc::now() + Duration::days(Shelf::TRASH_DAYS - 1),
            })
            .await
            .expect("purged");
        let due = handler
            .handle(PurgePresentationTrash {
                now: Utc::now() + Duration::days(Shelf::TRASH_DAYS),
            })
            .await
            .expect("purged");

        assert_eq!(early, Vec::<String>::new());
        assert_eq!(due, ["Backend at Acme"]);
        assert_eq!(presentations.all().await.expect("read").len(), 0);
    }

    #[tokio::test]
    async fn only_the_owner_moves_a_presentation() {
        let (handler, _, id) = world().await;

        let refused = handler
            .handle(TrashPresentation {
                actor: Actor::Visitor,
                id,
            })
            .await;

        assert!(matches!(refused, Err(ResumeError::AccessDenied(_))));
    }
}
