//! Presentations as they were sent: frozen when the owner invites a
//! recruiter, then read by that recruiter only, while their access lasts.

mod freeze;
mod ports;
mod read;

pub use freeze::{FreezePresentation, FreezePresentationHandler, SentDto};
pub use ports::{ReaderAccess, ReaderAccessCheck};
pub use read::{
    ListSent, ReadSentPresentation, ReadSentPresentationHandler, Reading, SentPresentationDto,
    SentSummaryDto, ViewDto,
};

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use resume_domain::{
        CatalogueRepository, Presentation, PresentationId, PresentationRepository, Selection,
        SentSection, Subject, Telling,
    };
    use sk_kernel::{Actor, CommandHandler, Grant, Language, QueryHandler};

    use super::*;
    use crate::testing::build::{experience, slug};
    use crate::testing::{
        FixedAccess, FixedProjects, InMemoryCatalogue, InMemoryPresentations, InMemorySnapshots,
    };

    fn owner() -> Actor {
        Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        }
    }

    struct World {
        catalogue: Arc<InMemoryCatalogue>,
        snapshots: Arc<InMemorySnapshots>,
        freeze: FreezePresentationHandler<
            InMemoryPresentations,
            InMemoryCatalogue,
            FixedProjects,
            InMemorySnapshots,
        >,
        presentation: PresentationId,
    }

    async fn world() -> World {
        let catalogue = Arc::new(InMemoryCatalogue::default());
        catalogue
            .save_item(&experience("itech", "2022-01", &["backend"]), 0)
            .await
            .expect("saved");
        let presentations = Arc::new(InMemoryPresentations::default());
        let presentation = Presentation::new(
            PresentationId::generate(),
            Language::English,
            "Backend at Acme",
            Some("Hello"),
            vec![
                Selection::new(
                    Subject::Item(slug("itech")),
                    Telling::Angle(slug("backend")),
                )
                .expect("a selection"),
                Selection::new(
                    Subject::Project(slug("maduka")),
                    Telling::OwnText("Payments for Acme.".to_owned()),
                )
                .expect("a selection"),
            ],
        )
        .expect("a presentation");
        presentations.save(&presentation).await.expect("saved");
        let snapshots = Arc::new(InMemorySnapshots::default());
        World {
            freeze: FreezePresentationHandler::new(
                presentations,
                catalogue.clone(),
                Arc::new(FixedProjects(vec!["maduka"])),
                snapshots.clone(),
            ),
            catalogue,
            snapshots,
            presentation: presentation.id(),
        }
    }

    async fn sent(world: &World) -> SentDto {
        world
            .freeze
            .handle(FreezePresentation {
                actor: owner(),
                presentation: world.presentation.to_string(),
            })
            .await
            .expect("frozen")
    }

    fn reader(
        world: &World,
        account: uuid::Uuid,
        access: ReaderAccess,
    ) -> ReadSentPresentationHandler<InMemorySnapshots, FixedAccess> {
        ReadSentPresentationHandler::new(
            world.snapshots.clone(),
            Arc::new(FixedAccess { account, access }),
        )
    }

    fn recruiter(id: uuid::Uuid) -> Actor {
        Actor::Account {
            id,
            grants: vec![Grant::Recruiter],
        }
    }

    #[tokio::test]
    async fn only_the_owner_sends_a_presentation() {
        let world = world().await;

        let refused = world
            .freeze
            .handle(FreezePresentation {
                actor: recruiter(uuid::Uuid::new_v4()),
                presentation: world.presentation.to_string(),
            })
            .await;

        assert!(matches!(refused, Err(crate::ResumeError::AccessDenied(_))));
    }

    #[tokio::test]
    async fn what_was_sent_does_not_follow_the_catalogue() {
        let world = world().await;
        let sent = sent(&world).await;
        world
            .catalogue
            .save_item(&experience("itech", "2023-01", &[]), 0)
            .await
            .expect("changed");
        let account = uuid::Uuid::new_v4();

        let reading = reader(&world, account, ReaderAccess::Granted)
            .handle(ReadSentPresentation {
                actor: recruiter(account),
                id: sent.id,
            })
            .await
            .expect("read");

        let Reading::Readable(presentation) = reading else {
            panic!("readable expected, got {reading:?}");
        };
        let SentSection::Item(item) = &presentation.content.sections[0] else {
            panic!("an item comes first");
        };
        assert_eq!(item.started.as_deref(), Some("2022-01"));
        assert_eq!(item.highlights, ["backend work"]);
        let SentSection::Project(project) = &presentation.content.sections[1] else {
            panic!("a project comes second");
        };
        assert_eq!(project.tagline, "Payments for Acme.");
        assert_eq!(world.snapshots.view_count(), 1);
    }

    #[tokio::test]
    async fn a_recruiter_reads_only_while_invited() {
        let world = world().await;
        let sent = sent(&world).await;
        let invited = uuid::Uuid::new_v4();
        let read = |actor: Actor, access: ReaderAccess| {
            let handler = reader(&world, invited, access);
            let id = sent.id.clone();
            async move {
                handler
                    .handle(ReadSentPresentation { actor, id })
                    .await
                    .expect("answered")
            }
        };

        assert_eq!(
            read(Actor::Visitor, ReaderAccess::Granted).await,
            Reading::SignInRequired
        );
        assert_eq!(
            read(recruiter(uuid::Uuid::new_v4()), ReaderAccess::Granted).await,
            Reading::NotFound
        );
        assert_eq!(
            read(recruiter(invited), ReaderAccess::Expired).await,
            Reading::Expired
        );
        assert_eq!(
            read(recruiter(invited), ReaderAccess::Revoked).await,
            Reading::Revoked
        );
        assert!(matches!(
            read(owner(), ReaderAccess::None).await,
            Reading::Readable(_)
        ));
        assert_eq!(
            world.snapshots.view_count(),
            0,
            "the owner's visits are not views"
        );
    }

    #[tokio::test]
    async fn the_owner_sees_who_read_what_was_sent() {
        let world = world().await;
        let sent = sent(&world).await;
        let invited = uuid::Uuid::new_v4();
        let handler = reader(&world, invited, ReaderAccess::Granted);
        for _ in 0..2 {
            handler
                .handle(ReadSentPresentation {
                    actor: recruiter(invited),
                    id: sent.id.clone(),
                })
                .await
                .expect("read");
        }

        let listed = handler
            .handle(ListSent {
                actor: owner(),
                presentation: world.presentation.to_string(),
            })
            .await
            .expect("listed");

        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id.to_string(), sent.id);
        assert_eq!(listed[0].views.len(), 2);
        assert!(listed[0].views.iter().all(|view| view.account == invited));
        assert!(
            handler
                .handle(ListSent {
                    actor: recruiter(invited),
                    presentation: world.presentation.to_string(),
                })
                .await
                .is_err(),
            "only the owner follows the visits"
        );
    }
}
