//! `PgAuditTrail` against a real PostgreSQL. These tests need
//! `DATABASE_URL`, so they are ignored by default: `make test-db`.

use chrono::{DateTime, Duration, TimeZone, Utc};
use sk_audit::{PgAuditTrail, PgJournalRecords};
use sk_kernel::{
    Actor, AuditEntry, AuditNote, AuditTrail, Grant, JournalQuery, Person, PersonalRecords, Subject,
};
use sqlx::PgPool;

fn at(minute: i64) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 21, 9, 0, 0)
        .single()
        .expect("a date")
        + Duration::minutes(minute)
}

fn entry(actor: &Actor, action: &'static str, id: &str, label: &str, minute: i64) -> AuditEntry {
    AuditEntry {
        note: AuditNote::new(actor, action, Subject::new("article", id)).labelled(label),
        occurred: at(minute),
    }
}

#[sqlx::test(migrations = "../../../migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_change_repeated_a_moment_later_stays_one_line(pool: PgPool) {
    let journal = PgAuditTrail::new(pool);
    let owner = Actor::Account {
        id: uuid::Uuid::new_v4(),
        grants: vec![Grant::Owner],
    };

    for (action, label, minute) in [
        ("written", "Le cache", 0),
        ("written", "Le cache, revu", 10),
        ("published", "Le cache, revu", 11),
        ("written", "Le cache, encore", 12),
        ("written", "Le cache, plus tard", 60),
    ] {
        journal
            .record(entry(&owner, action, "a", label, minute))
            .await
            .expect("recorded");
    }

    journal
        .record(entry(&Actor::Visitor, "deleted", "b", "Ancien", 61))
        .await
        .expect("recorded");

    let page = journal
        .entries(JournalQuery::default())
        .await
        .expect("read");

    let lines: Vec<_> = page
        .entries
        .items
        .iter()
        .map(|line| (line.action.as_str(), line.label.as_str(), line.occurred))
        .collect();
    assert_eq!(
        lines,
        [
            ("deleted", "Ancien", at(61)),
            ("written", "Le cache, plus tard", at(60)),
            ("written", "Le cache, encore", at(12)),
            ("published", "Le cache, revu", at(11)),
            ("written", "Le cache, revu", at(10)),
        ]
    );
    assert_eq!(page.entries.items[0].actor, None);
    assert_eq!(page.kinds, [("article".to_owned(), 5)]);
}

#[sqlx::test(migrations = "../../../migrations")]
#[ignore = "needs DATABASE_URL"]
async fn the_journal_is_read_by_kind_and_name(pool: PgPool) {
    let journal = PgAuditTrail::new(pool);
    let owner = Actor::Account {
        id: uuid::Uuid::new_v4(),
        grants: vec![Grant::Owner],
    };
    journal
        .record(entry(&owner, "trashed", "a", "Le cache 100%", 0))
        .await
        .expect("recorded");
    journal
        .record(AuditEntry {
            note: AuditNote::new(&owner, "removed", Subject::new("topic", "rust")).labelled("Rust"),
            occurred: at(1),
        })
        .await
        .expect("recorded");

    let topics = journal
        .entries(JournalQuery {
            kind: Some("topic".to_owned()),
            ..JournalQuery::default()
        })
        .await
        .expect("read");
    let named = journal
        .entries(JournalQuery {
            text: "100%".to_owned(),
            ..JournalQuery::default()
        })
        .await
        .expect("read");
    let nothing = journal
        .entries(JournalQuery {
            text: "_".to_owned(),
            ..JournalQuery::default()
        })
        .await
        .expect("read");

    assert_eq!(topics.entries.total, 1);
    assert_eq!(topics.entries.items[0].label, "Rust");
    assert_eq!(topics.kinds.len(), 2, "every kind is counted");
    assert_eq!(named.entries.items[0].id, "a");
    assert_eq!(nothing.entries.total, 0);
}

#[sqlx::test(migrations = "../../../migrations")]
#[ignore = "needs DATABASE_URL"]
async fn a_name_goes_off_the_journal(pool: PgPool) {
    let journal = PgAuditTrail::new(pool.clone());
    let grace = uuid::Uuid::new_v4();
    let client = Actor::Account {
        id: grace,
        grants: vec![Grant::Client],
    };

    for (actor, id, label) in [
        (&Actor::Visitor, "a", "Acme · Grace Hopper"),
        (&client, "b", "Acme · Stock"),
        (&Actor::Visitor, "c", "Le cache"),
    ] {
        journal
            .record(entry(actor, "done", id, label, 0))
            .await
            .expect("recorded");
    }

    let records = PgJournalRecords::new(pool);
    let person = Person {
        account: grace,
        first_name: "Grace".to_owned(),
        last_name: "Hopper".to_owned(),
        shown_name: "Grace Hopper".to_owned(),
        email: "grace@example.com".to_owned(),
    };
    let gathered = records.gather(&person).await.expect("gathered");
    assert_eq!(gathered["journal"].as_array().map(Vec::len), Some(2));

    records.erase(&person).await.expect("erased");
    let page = journal
        .entries(JournalQuery::default())
        .await
        .expect("read");
    assert!(
        page.entries
            .items
            .iter()
            .any(|line| line.label == "Acme · …")
    );
}
