//! Presentations as they were sent: frozen when the owner invites a
//! recruiter, then read by that recruiter only, while their access lasts.

mod download;
mod freeze;
mod ports;
mod read;
mod reading;

pub use download::{Download, DownloadSentPresentation, DownloadSentPresentationHandler};
pub use freeze::{
    FreezePresentation, FreezePresentationHandler, PreviewPresentation, PreviewPresentationHandler,
    SentDto,
};
pub use ports::{PresentationTypesetter, ReaderAccess, ReaderAccessCheck, TypesetError};
pub use read::{
    DownloadDto, ListSent, ReadSentPresentation, ReadSentPresentationHandler, Reading, ReadingDto,
    SentPresentationDto, SentSummaryDto, SpotDto, ViewDto,
};
pub use reading::{RecordReading, RecordReadingHandler, Recorded};

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use resume_domain::{
        CatalogueRepository, Presentation, PresentationId, PresentationRepository, Selection,
        SentSection, Subject, Telling,
    };
    use sk_kernel::{Actor, CommandHandler, Grant, Language, QueryHandler};

    use super::*;
    use crate::ResumeError;
    use crate::testing::build::{experience, slug};
    use crate::testing::{
        FakeTypesetter, FixedAccess, FixedProjects, InMemoryCatalogue, InMemoryPresentations,
        InMemorySnapshots,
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
    async fn a_draft_is_previewed_as_it_would_be_sent_without_being_stored() {
        let world = world().await;
        let selection =
            |subject: &str, slug: &str, own_text: Option<&str>| crate::presentation::SelectionDto {
                subject: subject.to_owned(),
                slug: slug.to_owned(),
                angle: None,
                own_text: own_text.map(str::to_owned),
            };

        let preview = PreviewPresentationHandler::new(
            world.catalogue.clone(),
            Arc::new(FixedProjects(vec!["maduka"])),
        );
        let content = preview
            .handle(PreviewPresentation {
                actor: owner(),
                language: Language::English,
                hook: Some("  ".to_owned()),
                selections: vec![
                    selection("project", "maduka", Some("For you.")),
                    selection("item", "itech", None),
                ],
            })
            .await
            .expect("previewed");

        assert_eq!(content.hook, None, "a blank hook is no hook");

        let SentSection::Project(project) = &content.sections[0] else {
            panic!("the project comes first, as in the draft");
        };

        assert_eq!(project.tagline, "For you.");
        assert!(matches!(content.sections[1], SentSection::Item(_)));
        assert_eq!(world.snapshots.view_count(), 0);
        assert!(
            preview
                .handle(PreviewPresentation {
                    actor: recruiter(uuid::Uuid::new_v4()),
                    language: Language::English,
                    hook: None,
                    selections: Vec::new(),
                })
                .await
                .is_err(),
            "only the owner previews"
        );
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

    fn downloader(
        world: &World,
        account: uuid::Uuid,
        access: ReaderAccess,
        broken: bool,
    ) -> DownloadSentPresentationHandler<InMemorySnapshots, FixedAccess, FakeTypesetter> {
        DownloadSentPresentationHandler::new(
            world.snapshots.clone(),
            Arc::new(FixedAccess { account, access }),
            Arc::new(FakeTypesetter { broken }),
        )
    }

    fn download_count(world: &World) -> usize {
        world
            .snapshots
            .downloads
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    #[tokio::test]
    async fn a_download_follows_the_rule_of_reading_and_only_a_recruiter_s_is_recorded() {
        let world = world().await;
        let sent = sent(&world).await;
        let invited = uuid::Uuid::new_v4();
        let download = |actor: Actor, access: ReaderAccess| {
            let handler = downloader(&world, invited, access, false);
            let id = sent.id.clone();
            async move {
                handler
                    .handle(DownloadSentPresentation { actor, id })
                    .await
                    .expect("answered")
            }
        };

        assert_eq!(
            download(recruiter(invited), ReaderAccess::Expired).await,
            Download::Refused(Reading::Expired)
        );
        assert_eq!(
            download(recruiter(uuid::Uuid::new_v4()), ReaderAccess::Granted).await,
            Download::Refused(Reading::NotFound)
        );
        assert!(matches!(
            download(owner(), ReaderAccess::None).await,
            Download::Ready { .. }
        ));
        assert_eq!(
            download_count(&world),
            0,
            "the owner's downloads are not counted"
        );

        let Download::Ready { pdf, .. } = download(recruiter(invited), ReaderAccess::Granted).await
        else {
            panic!("an invited recruiter downloads");
        };

        assert_eq!(pdf, b"Backend at Acme");
        assert_eq!(download_count(&world), 1);
    }

    #[tokio::test]
    async fn a_file_that_cannot_be_made_is_not_counted_as_downloaded() {
        let world = world().await;
        let sent = sent(&world).await;
        let invited = uuid::Uuid::new_v4();
        let failed = downloader(&world, invited, ReaderAccess::Granted, true)
            .handle(DownloadSentPresentation {
                actor: recruiter(invited),
                id: sent.id.clone(),
            })
            .await;
        assert!(matches!(failed, Err(ResumeError::Typeset(_))));
        assert_eq!(download_count(&world), 0);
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

    fn recorder(
        world: &World,
        account: uuid::Uuid,
        access: ReaderAccess,
    ) -> RecordReadingHandler<InMemorySnapshots, FixedAccess> {
        RecordReadingHandler::new(
            world.snapshots.clone(),
            Arc::new(FixedAccess { account, access }),
        )
    }

    fn stays(pairs: &[(&str, u32)]) -> Vec<(String, u32)> {
        pairs
            .iter()
            .map(|(spot, seconds)| ((*spot).to_owned(), *seconds))
            .collect()
    }

    #[tokio::test]
    async fn an_invited_reader_s_time_is_totalled_per_spot() {
        let world = world().await;
        let sent = sent(&world).await;
        let invited = uuid::Uuid::new_v4();
        let handler = recorder(&world, invited, ReaderAccess::Granted);

        for report in [
            stays(&[("hook", 5), ("section-0", 12)]),
            stays(&[("section-0", 600), ("section-9", 4), ("footer", 3)]),
        ] {
            handler
                .handle(RecordReading {
                    actor: recruiter(invited),
                    snapshot: sent.id.clone(),
                    stays: report,
                    opened: Some("section-1".to_owned()),
                })
                .await
                .expect("recorded");
        }

        let listed = reader(&world, invited, ReaderAccess::Granted)
            .handle(ListSent {
                actor: owner(),
                presentation: world.presentation.to_string(),
            })
            .await
            .expect("listed");

        let spots: Vec<(&str, &str)> = listed[0]
            .spots
            .iter()
            .map(|spot| (spot.spot.as_str(), spot.kind))
            .collect();
        assert_eq!(
            spots,
            [
                ("hook", "hook"),
                ("section-0", "item"),
                ("section-1", "project")
            ]
        );
        let total = |spot: &str| {
            listed[0]
                .readings
                .iter()
                .find(|reading| reading.spot == spot)
                .map(|reading| (reading.seconds, reading.opens))
        };
        assert_eq!(total("hook"), Some((5, 0)));
        // A report holds a minute at most; spots it does not have are left out.
        assert_eq!(total("section-0"), Some((72, 0)));
        assert_eq!(total("section-1"), Some((0, 2)));
        assert_eq!(listed[0].readings.len(), 3);
    }

    #[tokio::test]
    async fn the_owner_and_a_reader_whose_access_is_over_are_not_counted() {
        let world = world().await;
        let sent = sent(&world).await;
        let invited = uuid::Uuid::new_v4();
        let report = |actor: Actor, access: ReaderAccess| {
            let handler = recorder(&world, invited, access);
            let snapshot = sent.id.clone();
            async move {
                handler
                    .handle(RecordReading {
                        actor,
                        snapshot,
                        stays: stays(&[("hook", 10)]),
                        opened: None,
                    })
                    .await
                    .expect("answered")
            }
        };

        assert_eq!(
            report(owner(), ReaderAccess::Granted).await,
            Recorded::Ignored
        );
        assert_eq!(
            report(Actor::Visitor, ReaderAccess::Granted).await,
            Recorded::Ignored
        );
        assert_eq!(
            report(recruiter(invited), ReaderAccess::Expired).await,
            Recorded::Ignored
        );
        assert_eq!(
            report(recruiter(invited), ReaderAccess::Granted).await,
            Recorded::Kept
        );
        assert_eq!(
            world
                .snapshots
                .readings
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .len(),
            1
        );
    }
}
