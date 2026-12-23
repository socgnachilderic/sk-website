//! Integration tests against a real PostgreSQL server.
//!
//! `sqlx::test` creates a fresh database per test and applies the migrations.
//! They need `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p site_infrastructure -- --ignored
//! ```

use site_domain::{JourneyStep, Quote, QuoteRepository, QuoteSlug, QuoteTranslation};
use site_infrastructure::postgres::PgQuoteRepository;
use sk_kernel::{Language, RepositoryError};
use sqlx::PgPool;

fn slug(value: &str) -> QuoteSlug {
    value.parse().expect("valid slug")
}

/// An English quote, translated into French, whose texts end with `version`.
fn quote(name: &str, version: &str) -> Quote {
    Quote::new(
        slug(name),
        "en".parse().expect("valid code"),
        [
            (
                Language::English,
                QuoteTranslation::new(
                    &format!("A complex system that works {version}"),
                    "John Gall",
                    Some("Systemantics"),
                    Some("1975"),
                    None,
                )
                .expect("valid translation"),
            ),
            (
                Language::French,
                QuoteTranslation::new(
                    &format!("Un système complexe qui fonctionne {version}"),
                    "John Gall",
                    Some("Systemantics"),
                    None,
                    Some("traduit de l'anglais"),
                )
                .expect("valid translation"),
            ),
        ],
    )
    .expect("valid quote")
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn saves_and_finds_a_quote(pool: PgPool) {
    let repository = PgQuoteRepository::new(pool);
    let saved = quote("gall", "v1");
    repository.save(&saved).await.expect("save succeeds");

    let found = repository
        .find(&slug("gall"))
        .await
        .expect("query succeeds");

    assert_eq!(found, Some(saved));
    assert_eq!(
        repository
            .find(&slug("nowhere"))
            .await
            .expect("query succeeds"),
        None
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn saving_again_replaces_the_quote(pool: PgPool) {
    let repository = PgQuoteRepository::new(pool);
    repository
        .save(&quote("gall", "v1"))
        .await
        .expect("first save");
    repository
        .save(&quote("gall", "v2"))
        .await
        .expect("second save");

    let found = repository
        .find(&slug("gall"))
        .await
        .expect("query succeeds");

    assert_eq!(found, Some(quote("gall", "v2")));
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn reads_the_journey_in_order_and_replaces_it(pool: PgPool) {
    let repository = PgQuoteRepository::new(pool);

    for name in ["gall", "delphi"] {
        repository
            .save(&quote(name, name))
            .await
            .expect("save succeeds");
    }

    repository
        .set_journey(&[
            (JourneyStep::Response, slug("gall")),
            (JourneyStep::Interface, slug("delphi")),
            (JourneyStep::LongLoop, slug("gall")),
        ])
        .await
        .expect("journey set");

    let journey = repository.journey().await.expect("query succeeds");
    let steps: Vec<_> = journey
        .iter()
        .map(|(step, quote)| (*step, quote.slug().to_string()))
        .collect();
    assert_eq!(
        steps,
        [
            (JourneyStep::Interface, "delphi".to_owned()),
            (JourneyStep::LongLoop, "gall".to_owned()),
            (JourneyStep::Response, "gall".to_owned()),
        ]
    );
    assert_eq!(journey[0].1, quote("delphi", "delphi"));

    repository
        .set_journey(&[(JourneyStep::Api, slug("gall"))])
        .await
        .expect("journey replaced");
    let replaced = repository.journey().await.expect("query succeeds");
    assert_eq!(replaced.len(), 1);
    assert_eq!(replaced[0].0, JourneyStep::Api);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_journey_naming_an_unknown_quote_changes_nothing(pool: PgPool) {
    let repository = PgQuoteRepository::new(pool);
    repository
        .save(&quote("gall", "v1"))
        .await
        .expect("save succeeds");
    repository
        .set_journey(&[(JourneyStep::Api, slug("gall"))])
        .await
        .expect("journey set");

    let result = repository
        .set_journey(&[
            (JourneyStep::Domain, slug("gall")),
            (JourneyStep::Data, slug("nowhere")),
        ])
        .await;

    assert!(matches!(result, Err(RepositoryError::Storage(_))));
    let journey = repository.journey().await.expect("query succeeds");
    assert_eq!(journey.len(), 1);
    assert_eq!(journey[0].0, JourneyStep::Api);
}

mod reading_and_posts {
    use std::collections::BTreeMap;

    use site_domain::{
        Book, BookText, Network, NotablePost, NotablePostRepository, PostText, Quote,
        QuoteRepository, QuoteTranslation, ReadingRepository,
    };
    use site_infrastructure::postgres::{
        PgNotablePostRepository, PgQuoteRepository, PgReadingRepository,
    };
    use sk_kernel::Language;
    use sqlx::PgPool;

    fn in_every_language<T: Clone>(value: &T) -> BTreeMap<Language, T> {
        Language::ALL
            .into_iter()
            .map(|language| (language, value.clone()))
            .collect()
    }

    fn quote(slug: &str) -> Quote {
        let text = |note: Option<&str>| {
            QuoteTranslation::new("Know thyself.", "Delphi", Some("Maxims"), None, note)
                .expect("a text")
        };
        Quote::new(
            slug.parse().expect("a slug"),
            "en".parse().expect("a code"),
            [
                (Language::English, text(None)),
                (Language::French, text(Some("traduit de l'anglais"))),
            ],
        )
        .expect("a quote")
    }

    fn book(slug: &str, passage: &str, note: Option<&str>) -> Book {
        let text = BookText::new("Maxims", "Delphi", note).expect("a text");
        Book::new(
            slug.parse().expect("a slug"),
            passage.parse().expect("a slug"),
            Some(2021),
            in_every_language(&text),
        )
        .expect("a book")
    }

    fn post(slug: &str) -> NotablePost {
        let text = PostText::new("On boundaries", "Why contexts stay apart.").expect("a text");
        NotablePost::new(
            slug.parse().expect("a slug"),
            Network::GitHub,
            "https://github.com/example/discussions/1",
            "2026-10".parse().expect("a month"),
            in_every_language(&text),
        )
        .expect("a post")
    }

    #[ignore = "requires PostgreSQL: set DATABASE_URL"]
    #[sqlx::test(migrations = "../../../../migrations")]
    async fn the_notebook_reads_back_with_its_passages(pool: PgPool) {
        let quotes = PgQuoteRepository::new(pool.clone());
        quotes.save(&quote("delphi")).await.expect("saved");
        quotes.save(&quote("socrates")).await.expect("saved");
        let reading = PgReadingRepository::new(pool);

        reading
            .replace_books(&[
                book("maxims", "delphi", Some("Read twice.")),
                book("apology", "socrates", None),
            ])
            .await
            .expect("saved");
        reading
            .replace_books(&[book("apology", "socrates", None)])
            .await
            .expect("replaced");

        assert_eq!(
            reading.books().await.expect("read"),
            [(book("apology", "socrates", None), quote("socrates"))]
        );
    }

    #[ignore = "requires PostgreSQL: set DATABASE_URL"]
    #[sqlx::test(migrations = "../../../../migrations")]
    async fn a_book_without_its_quote_changes_nothing(pool: PgPool) {
        PgQuoteRepository::new(pool.clone())
            .save(&quote("delphi"))
            .await
            .expect("saved");
        let reading = PgReadingRepository::new(pool);
        reading
            .replace_books(&[book("maxims", "delphi", None)])
            .await
            .expect("saved");

        let result = reading
            .replace_books(&[book("apology", "nowhere", None)])
            .await;

        assert!(result.is_err());
        assert_eq!(reading.books().await.expect("read").len(), 1);
    }

    #[ignore = "requires PostgreSQL: set DATABASE_URL"]
    #[sqlx::test(migrations = "../../../../migrations")]
    async fn posts_read_back_in_their_order(pool: PgPool) {
        let posts = PgNotablePostRepository::new(pool);

        posts
            .replace_posts(&[post("second"), post("first")])
            .await
            .expect("saved");

        assert_eq!(
            posts.posts().await.expect("read"),
            [post("second"), post("first")]
        );
    }
}
