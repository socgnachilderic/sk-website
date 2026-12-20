//! `PgSearchIndex` against a real PostgreSQL. These tests need
//! `DATABASE_URL`, so they are ignored by default: `make test-db`.

use sk_kernel::{Actor, Grant, SearchDocument, SearchIndex, SearchQuery, Visibility};
use sk_search::PgSearchIndex;
use sqlx::PgPool;

const RECRUITERS: &str = "recruiters";

fn document(id: &str, title: &str, terms: &[&str], visibility: Visibility) -> SearchDocument {
    SearchDocument {
        index: RECRUITERS,
        id: id.to_owned(),
        title: title.to_owned(),
        subtitle: terms.first().map(|term| (*term).to_owned()),
        terms: terms.iter().map(|term| (*term).to_owned()).collect(),
        visibility,
    }
}

fn query(text: &str, reader: Actor) -> SearchQuery {
    SearchQuery {
        index: RECRUITERS,
        text: text.to_owned(),
        reader,
        limit: 8,
    }
}

fn owner() -> Actor {
    Actor::Account {
        id: uuid::Uuid::nil(),
        grants: vec![Grant::Owner],
    }
}

async fn found(index: &PgSearchIndex, text: &str, reader: Actor) -> Vec<String> {
    index
        .search(query(text, reader))
        .await
        .expect("searched")
        .into_iter()
        .map(|hit| hit.id)
        .collect()
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../migrations")]
async fn finds_by_the_start_of_a_word_first_then_anywhere_then_by_resemblance(pool: PgPool) {
    let index = PgSearchIndex::new(pool);
    index
        .upsert(vec![
            document(
                "ada",
                "Adèle Martin",
                &["ada@acme.example", "Acme"],
                Visibility::Private,
            ),
            document(
                "jonas",
                "Jonas Weber",
                &["jonas@globex.example", "Globex"],
                Visibility::Private,
            ),
            document(
                "nadia",
                "Nadia Kemayou",
                &["nadia@initech.example"],
                Visibility::Private,
            ),
        ])
        .await
        .expect("indexed");

    assert_eq!(found(&index, "ADELE", owner()).await, ["ada"]);
    // `ad` starts Adèle and sits inside Nadia: the start of a word comes first.
    assert_eq!(found(&index, "ad", owner()).await, ["ada", "nadia"]);
    assert_eq!(found(&index, "globex", owner()).await, ["jonas"]);
    // A typo still finds the word it resembles.
    assert_eq!(found(&index, "Kemayu", owner()).await, ["nadia"]);
    // One letter is not searched.
    assert_eq!(found(&index, "a", owner()).await, Vec::<String>::new());
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../migrations")]
async fn a_reader_only_finds_what_they_may_see(pool: PgPool) {
    let index = PgSearchIndex::new(pool);
    index
        .upsert(vec![
            document("ada", "Adèle Martin", &[], Visibility::Private),
            document("adam", "Adam Smith", &[], Visibility::Public),
        ])
        .await
        .expect("indexed");

    assert_eq!(found(&index, "ad", Actor::Visitor).await, ["adam"]);
    assert_eq!(found(&index, "ad", owner()).await.len(), 2);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../migrations")]
async fn a_document_is_replaced_removed_and_cleared(pool: PgPool) {
    let index = PgSearchIndex::new(pool);
    index
        .upsert(vec![document(
            "ada",
            "Adèle Martin",
            &[],
            Visibility::Private,
        )])
        .await
        .expect("indexed");
    index
        .upsert(vec![document(
            "ada",
            "Ada Lovelace",
            &[],
            Visibility::Private,
        )])
        .await
        .expect("replaced");

    assert_eq!(found(&index, "martin", owner()).await, Vec::<String>::new());
    assert_eq!(found(&index, "lovelace", owner()).await, ["ada"]);

    index.remove(RECRUITERS, "ada").await.expect("removed");
    assert_eq!(
        found(&index, "lovelace", owner()).await,
        Vec::<String>::new()
    );

    index
        .upsert(vec![document(
            "jonas",
            "Jonas Weber",
            &[],
            Visibility::Private,
        )])
        .await
        .expect("indexed");
    index.clear(RECRUITERS).await.expect("cleared");
    assert_eq!(found(&index, "jonas", owner()).await, Vec::<String>::new());
}
