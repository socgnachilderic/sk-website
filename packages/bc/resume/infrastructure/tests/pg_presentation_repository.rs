//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default: `make test-db`.

use resume_domain::{
    Presentation, PresentationId, PresentationRepository, Selection, Subject, Telling,
};
use resume_infrastructure::postgres::PgPresentationRepository;
use sk_kernel::{Language, Slug};
use sqlx::PgPool;

fn slug(value: &str) -> Slug {
    value.parse().expect("a slug")
}

fn presentation(title: &str, selections: Vec<Selection>) -> Presentation {
    Presentation::new(
        PresentationId::generate(),
        Language::English,
        title,
        Some("Five years of payments."),
        selections,
    )
    .expect("a presentation")
}

fn chosen(subject: Subject, telling: Telling) -> Selection {
    Selection::new(subject, telling).expect("a selection")
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn reads_back_a_presentation_in_its_order(pool: PgPool) {
    let repository = PgPresentationRepository::new(pool);
    let saved = presentation(
        "Backend at Acme",
        vec![
            chosen(
                Subject::Project(slug("maduka")),
                Telling::OwnText("Payments.".to_owned()),
            ),
            chosen(
                Subject::Item(slug("itech")),
                Telling::Angle(slug("backend")),
            ),
            chosen(Subject::Item(slug("rust")), Telling::AsCatalogued),
        ],
    );

    repository.save(&saved).await.expect("saved");

    let found = repository
        .find(saved.id())
        .await
        .expect("read")
        .expect("found");
    assert_eq!(found, saved);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn saving_again_replaces_the_selections(pool: PgPool) {
    let repository = PgPresentationRepository::new(pool);
    let first = presentation(
        "Backend at Acme",
        vec![
            chosen(Subject::Item(slug("itech")), Telling::AsCatalogued),
            chosen(Subject::Item(slug("rust")), Telling::AsCatalogued),
        ],
    );
    repository.save(&first).await.expect("saved");

    let reordered = Presentation::new(
        first.id(),
        Language::French,
        "Backend chez Acme",
        None,
        vec![chosen(Subject::Item(slug("rust")), Telling::AsCatalogued)],
    )
    .expect("a presentation");
    repository.save(&reordered).await.expect("saved again");

    assert_eq!(repository.all().await.expect("read"), [reordered]);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn deletes_a_presentation(pool: PgPool) {
    let repository = PgPresentationRepository::new(pool);
    let saved = presentation(
        "Backend at Acme",
        vec![chosen(Subject::Item(slug("itech")), Telling::AsCatalogued)],
    );
    repository.save(&saved).await.expect("saved");

    repository.delete(saved.id()).await.expect("deleted");

    assert!(repository.find(saved.id()).await.expect("read").is_none());
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_snapshot_outlives_its_presentation(pool: PgPool) {
    use resume_domain::{
        DownloadEvent, PresentationSnapshot, SentProject, SentSection, SnapshotContent, SnapshotId,
        SnapshotRepository, ViewEvent,
    };
    use resume_infrastructure::postgres::PgSnapshotRepository;

    let presentations = PgPresentationRepository::new(pool.clone());
    let snapshots = PgSnapshotRepository::new(pool);
    let saved = presentation("Backend at Acme", vec![]);
    presentations.save(&saved).await.expect("saved");
    let snapshot = PresentationSnapshot {
        id: SnapshotId::generate(),
        presentation: Some(saved.id()),
        language: Language::English,
        title: "Backend at Acme".to_owned(),
        sent_at: chrono::DateTime::from_timestamp(1_800_000_000, 0).expect("a date"),
        content: SnapshotContent {
            version: SnapshotContent::VERSION,
            hook: None,
            profile: None,
            sections: vec![SentSection::Project(SentProject {
                slug: "maduka".to_owned(),
                title: "Maduka".to_owned(),
                tagline: "Payments".to_owned(),
                started: "2024-01".to_owned(),
                technologies: vec![],
            })],
        },
    };
    snapshots.add(&snapshot).await.expect("added");
    let view = ViewEvent {
        snapshot: snapshot.id,
        account: uuid::Uuid::new_v4(),
        viewed_at: snapshot.sent_at,
    };
    snapshots.record_view(view).await.expect("recorded");
    let download = DownloadEvent {
        snapshot: snapshot.id,
        account: view.account,
        downloaded_at: snapshot.sent_at,
    };
    snapshots.record_download(download).await.expect("recorded");
    assert_eq!(
        snapshots
            .of_presentation(saved.id())
            .await
            .expect("listed")
            .len(),
        1
    );

    presentations.delete(saved.id()).await.expect("deleted");

    let kept = snapshots
        .find(snapshot.id)
        .await
        .expect("read")
        .expect("kept");
    assert_eq!(kept.presentation, None);
    assert_eq!(kept.content, snapshot.content);
    assert_eq!(snapshots.views(snapshot.id).await.expect("read"), [view]);
    assert_eq!(
        snapshots.downloads(snapshot.id).await.expect("read"),
        [download]
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn readings_are_totalled_per_reader_and_spot(pool: PgPool) {
    use resume_domain::{
        PresentationSnapshot, ReadingEvent, ReadingSpot, SnapshotContent, SnapshotId,
        SnapshotRepository,
    };
    use resume_infrastructure::postgres::{PgReadingRecords, PgSnapshotRepository};
    use sk_kernel::{Person, PersonalRecords};

    let snapshots = PgSnapshotRepository::new(pool.clone());
    let snapshot = PresentationSnapshot {
        id: SnapshotId::generate(),
        presentation: None,
        language: Language::English,
        title: "Backend at Acme".to_owned(),
        sent_at: chrono::DateTime::from_timestamp(1_800_000_000, 0).expect("a date"),
        content: SnapshotContent {
            version: SnapshotContent::VERSION,
            hook: Some("Hello".to_owned()),
            profile: None,
            sections: vec![],
        },
    };
    snapshots.add(&snapshot).await.expect("added");
    let reader = uuid::Uuid::new_v4();
    let at = |seconds: i64| {
        chrono::DateTime::from_timestamp(1_800_000_000 + seconds, 0).expect("a date")
    };

    for (seconds, moment) in [(12, at(60)), (30, at(10))] {
        let stay = ReadingEvent::stay(snapshot.id, reader, ReadingSpot::Hook, seconds, moment);
        snapshots.record_reading(stay).await.expect("recorded");
    }

    snapshots
        .record_reading(ReadingEvent::opening(
            snapshot.id,
            reader,
            ReadingSpot::Section(0),
            at(90),
        ))
        .await
        .expect("recorded");

    let mut readings = snapshots.readings(snapshot.id).await.expect("read");
    readings.sort_by_key(|reading| reading.spot);

    assert_eq!(readings.len(), 2);
    assert_eq!(
        (readings[0].spot, readings[0].seconds, readings[0].opens),
        (ReadingSpot::Hook, 42, 0)
    );
    assert_eq!(readings[0].last_at, at(60), "the latest moment is kept");
    assert_eq!((readings[1].seconds, readings[1].opens), (0, 1));

    // The reader may take a copy of it, then have it forgotten.
    let records = PgReadingRecords::new(pool);
    let person = Person {
        account: reader,
        first_name: "Grace".to_owned(),
        last_name: "Hopper".to_owned(),
        shown_name: "Grace Hopper".to_owned(),
        email: "grace@example.com".to_owned(),
    };
    let gathered = records.gather(&person).await.expect("gathered");
    assert_eq!(gathered["presentation_readings"][0]["seconds"], 42);
    records.erase(&person).await.expect("erased");
    assert_eq!(snapshots.readings(snapshot.id).await.expect("read"), []);
}
