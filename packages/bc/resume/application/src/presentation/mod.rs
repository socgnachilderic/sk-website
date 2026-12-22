//! The presentations the owner prepares for an application: a selection of
//! the catalogue and of the published projects, ordered and told for the
//! position aimed at. Only the owner reaches them.

mod compose;
mod dto;
mod ports;
mod read;
mod shelving;

pub(crate) use compose::selection_of;
pub use compose::{DuplicatePresentation, SavePresentation};
pub use dto::{ChoiceDto, ComposerDto, PresentationDto, SelectionDto};
pub use ports::{ProjectCard, ProjectDirectory};
pub use read::{GetComposer, GetPresentation, ListPresentations};
pub use shelving::{
    ArchivePresentation, DeletePresentation, EmptyPresentationTrash, PurgePresentationTrash,
    RestorePresentation, TrashPresentation, UnarchivePresentation,
};

use std::sync::Arc;

macro_rules! handler {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug)]
        pub struct $name<P, C, D> {
            presentations: Arc<P>,
            catalogue: Arc<C>,
            projects: Arc<D>,
        }

        impl<P, C, D> $name<P, C, D> {
            pub fn new(presentations: Arc<P>, catalogue: Arc<C>, projects: Arc<D>) -> Self {
                Self {
                    presentations,
                    catalogue,
                    projects,
                }
            }
        }
    };
}

handler!(
    /// The presentation queries, over the presentations, the catalogue and
    /// the published projects.
    PresentationQueryHandler
);
handler!(
    /// The presentation commands, over the presentations, the catalogue and
    /// the published projects.
    PresentationCommandHandler
);

#[cfg(test)]
mod tests {
    use sk_kernel::{Actor, CommandHandler, Grant, Language, QueryHandler};

    use super::*;
    use crate::ResumeError;
    use crate::testing::build::{experience, slug};
    use crate::testing::{FixedProjects, InMemoryCatalogue, InMemoryPresentations};
    use resume_domain::CatalogueRepository;

    struct Handler {
        queries: PresentationQueryHandler<InMemoryPresentations, InMemoryCatalogue, FixedProjects>,
        commands:
            PresentationCommandHandler<InMemoryPresentations, InMemoryCatalogue, FixedProjects>,
    }

    fn owner() -> Actor {
        Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        }
    }

    async fn handler() -> Handler {
        let catalogue = InMemoryCatalogue::default();
        catalogue
            .save_item(&experience("itech", "2022-01", &["backend"]), 0)
            .await
            .expect("saved");
        let presentations = Arc::new(InMemoryPresentations::default());
        let catalogue = Arc::new(catalogue);
        let projects = Arc::new(FixedProjects(vec!["maduka"]));
        Handler {
            queries: PresentationQueryHandler::new(
                presentations.clone(),
                catalogue.clone(),
                projects.clone(),
            ),
            commands: PresentationCommandHandler::new(presentations, catalogue, projects),
        }
    }

    fn chosen(subject: &str, slug: &str, angle: Option<&str>) -> SelectionDto {
        SelectionDto {
            subject: subject.to_owned(),
            slug: slug.to_owned(),
            angle: angle.map(str::to_owned),
            own_text: None,
        }
    }

    fn save(actor: Actor, selections: Vec<SelectionDto>) -> SavePresentation {
        SavePresentation {
            actor,
            id: None,
            language: Language::English,
            title: "Backend at Acme".to_owned(),
            hook: Some("Payments, five years.".to_owned()),
            selections,
        }
    }

    #[tokio::test]
    async fn only_the_owner_prepares_presentations() {
        let handler = handler().await;

        let refused = handler.commands.handle(save(Actor::Visitor, vec![])).await;
        let listed = handler
            .queries
            .handle(ListPresentations {
                actor: Actor::Account {
                    id: uuid::Uuid::new_v4(),
                    grants: vec![],
                },
            })
            .await;

        assert!(matches!(refused, Err(ResumeError::AccessDenied(_))));
        assert!(matches!(listed, Err(ResumeError::AccessDenied(_))));
    }

    #[tokio::test]
    async fn saves_items_told_from_their_angles_and_projects() {
        let handler = handler().await;

        let saved = handler
            .commands
            .handle(save(
                owner(),
                vec![
                    chosen("project", "maduka", None),
                    chosen("item", "itech", Some("backend")),
                ],
            ))
            .await
            .expect("saved");

        let found = handler
            .queries
            .handle(GetPresentation {
                actor: owner(),
                id: saved.id.clone(),
            })
            .await
            .expect("read");
        assert_eq!(found, Some(saved));
    }

    #[tokio::test]
    async fn refuses_what_does_not_exist() {
        let handler = handler().await;

        let item = handler
            .commands
            .handle(save(owner(), vec![chosen("item", "nowhere", None)]))
            .await;
        let angle = handler
            .commands
            .handle(save(owner(), vec![chosen("item", "itech", Some("devops"))]))
            .await;
        let project = handler
            .commands
            .handle(save(owner(), vec![chosen("project", "draft", None)]))
            .await;
        let unknown_id = handler
            .commands
            .handle(SavePresentation {
                id: Some(uuid::Uuid::new_v4().to_string()),
                ..save(owner(), vec![])
            })
            .await;

        assert!(matches!(item, Err(ResumeError::UnknownSubject { .. })));
        assert!(matches!(angle, Err(ResumeError::UnknownAngle { .. })));
        assert!(matches!(project, Err(ResumeError::UnknownSubject { .. })));
        assert!(matches!(unknown_id, Err(ResumeError::PresentationNotFound)));
    }

    #[tokio::test]
    async fn a_duplicate_is_a_new_presentation() {
        let handler = handler().await;
        let original = handler
            .commands
            .handle(save(owner(), vec![chosen("item", "itech", None)]))
            .await
            .expect("saved");

        let copy = handler
            .commands
            .handle(DuplicatePresentation {
                actor: owner(),
                id: original.id.clone(),
                title: "Backend at Globex".to_owned(),
            })
            .await
            .expect("copied");

        assert_ne!(copy.id, original.id);
        assert_eq!(copy.selections, original.selections);
        let all = handler
            .queries
            .handle(ListPresentations { actor: owner() })
            .await
            .expect("listed");
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].title, "Backend at Globex");
    }

    #[tokio::test]
    async fn the_composer_offers_items_then_projects() {
        let handler = handler().await;

        let composer = handler
            .queries
            .handle(GetComposer {
                actor: owner(),
                language: Language::French,
            })
            .await
            .expect("read");

        let offered: Vec<(&str, &str)> = composer
            .choices
            .iter()
            .map(|choice| (choice.subject, choice.slug.as_str()))
            .collect();
        assert_eq!(offered, [("item", "itech"), ("project", "maduka")]);
        assert_eq!(composer.choices[0].angles, [slug("backend").to_string()]);
    }
}
