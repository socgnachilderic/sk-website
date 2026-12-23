//! Integration tests of the failed sign-in counts against a real PostgreSQL
//! server. They need `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p identity_infrastructure -- --ignored
//! ```

use chrono::{TimeDelta, Utc};
use identity_domain::access::{Failures, SecretHash, ThrottleRepository};
use identity_infrastructure::postgres::PgThrottleRepository;
use sqlx::PgPool;

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn failures_add_up_and_are_forgotten(pool: PgPool) {
    let repository = PgThrottleRepository::new(pool);
    let key = SecretHash::of(b"identifier:owner@example.com");
    let other = SecretHash::of(b"address:203.0.113.7");
    let now = Utc::now();

    for _ in 0..3 {
        repository.record_failure(key, now).await.expect("recorded");
    }

    repository
        .record_failure(other, now)
        .await
        .expect("recorded");

    let failures = repository.failures(key, now).await.expect("read");
    assert_eq!(failures.map(|failures| failures.count), Some(3));

    repository.forget(key).await.expect("forgotten");
    assert_eq!(repository.failures(key, now).await.expect("read"), None);
    assert!(
        repository
            .failures(other, now)
            .await
            .expect("read")
            .is_some()
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_count_older_than_a_day_starts_over(pool: PgPool) {
    let repository = PgThrottleRepository::new(pool);
    let key = SecretHash::of(b"identifier:owner@example.com");
    let long_ago = Utc::now() - Failures::MEMORY - TimeDelta::minutes(1);

    for _ in 0..5 {
        repository
            .record_failure(key, long_ago)
            .await
            .expect("recorded");
    }

    let now = Utc::now();

    assert_eq!(repository.failures(key, now).await.expect("read"), None);
    let failures = repository.record_failure(key, now).await.expect("recorded");
    assert_eq!(failures.count, 1);
}
