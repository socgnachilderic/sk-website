//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p resume_infrastructure -- --ignored
//! ```

use chrono::Utc;
use resume_domain::{Availability, AvailabilityKind, AvailabilityRepository, AvailabilityStatus};
use resume_infrastructure::postgres::PgAvailabilityRepository;
use sqlx::PgPool;

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn an_availability_is_replaced_by_the_next(pool: PgPool) {
    let repository = PgAvailabilityRepository::new(pool);
    assert_eq!(repository.all().await.expect("query").len(), 0);

    for status in [AvailabilityStatus::Available, AvailabilityStatus::Listening] {
        repository
            .save(&Availability::state(
                AvailabilityKind::Mission,
                status,
                Utc::now(),
            ))
            .await
            .expect("saved");
    }

    let stored = repository.all().await.expect("query");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].status, AvailabilityStatus::Listening);
}
