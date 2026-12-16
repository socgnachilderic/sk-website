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
