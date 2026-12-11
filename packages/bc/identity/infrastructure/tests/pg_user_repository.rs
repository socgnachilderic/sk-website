//! Integration tests against a real PostgreSQL server.
//!
//! `sqlx::test` creates a fresh database per test and applies the migrations.
//! They need `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p identity_infrastructure -- --ignored
//! ```

use identity_domain::value_objects::{Email, JobTitle, Location, PersonName};
use identity_domain::{Role, User, UserProfile, UserRepository};
use identity_infrastructure::postgres::PgUserRepository;
use sqlx::PgPool;

/// The `users` table requires both the email and the phone number to be unique.
fn profile(email: &str, phone_number: &str) -> UserProfile {
    UserProfile {
        name: PersonName::new("Ada", "Lovelace").expect("valid name"),
        job_title: JobTitle::new("Developer").expect("valid job title"),
        birthdate: "1815-12-10".parse().expect("valid birthdate"),
        email: Email::parse(email).expect("valid email"),
        phone_number: phone_number.parse().expect("valid phone number"),
        location: Location::new("United Kingdom", "London").expect("valid location"),
    }
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn finds_an_inserted_user_by_email(pool: PgPool) {
    let repository = PgUserRepository::new(pool);
    let user = User::register(profile("ada@example.com", "+44 2079460000"));
    repository.insert(&user).await.expect("insert succeeds");

    let found = repository
        .find_by_email(&Email::parse("ada@example.com").expect("valid email"))
        .await
        .expect("query succeeds")
        .expect("user is found");

    assert_eq!(found, user);
    assert_eq!(found.profile(), user.profile());
    assert_eq!(found.role(), Role::Member);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn finds_the_superuser_only(pool: PgPool) {
    let repository = PgUserRepository::new(pool);
    repository
        .insert(&User::register(profile(
            "ada@example.com",
            "+44 2079460000",
        )))
        .await
        .expect("insert succeeds");
    assert_eq!(
        repository.find_superuser().await.expect("query succeeds"),
        None
    );

    let owner = User::register_superuser(profile("owner@example.com", "+237 690000000"));
    repository.insert(&owner).await.expect("insert succeeds");

    assert_eq!(
        repository.find_superuser().await.expect("query succeeds"),
        Some(owner)
    );
}
