//! Integration tests against a real PostgreSQL server.
//!
//! `sqlx::test` creates a fresh database per test and applies the migrations.
//! They need `DATABASE_URL`, so they are ignored by default:
//!
//! ```bash
//! cargo test -p identity_infrastructure -- --ignored
//! ```

use identity_domain::access::PhoneDigits;
use identity_domain::value_objects::{Email, JobTitle, Location, PersonName};
use identity_domain::{Account, AccountRepository, PersonalDetails, Profile};
use identity_infrastructure::postgres::PgAccountRepository;
use sk_kernel::{Grant, Language};
use sqlx::PgPool;

/// The `accounts` table requires both the email and the phone number to be unique.
fn profile(email: &str, phone_number: &str) -> Profile {
    Profile {
        name: PersonName::new("Ada", "Lovelace").expect("valid name"),
        email: Email::parse(email).expect("valid email"),
        phone_number: Some(phone_number.parse().expect("valid phone number")),
        details: Some(PersonalDetails {
            job_title: JobTitle::new("Developer").expect("valid job title"),
            birthdate: "1815-12-10".parse().expect("valid birthdate"),
            location: Location::new("United Kingdom", "London").expect("valid location"),
        }),
    }
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn finds_an_inserted_account_by_email(pool: PgPool) {
    let repository = PgAccountRepository::new(pool);
    let account = Account::register(profile("ada@example.com", "+44 2079460000"));
    repository.insert(&account).await.expect("insert succeeds");

    let found = repository
        .find_by_email(&Email::parse("ada@example.com").expect("valid email"))
        .await
        .expect("query succeeds")
        .expect("account is found");

    assert_eq!(found, account);
    assert_eq!(found.profile(), account.profile());
    assert!(!found.is_owner());
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn finds_an_account_by_its_phone_however_written(pool: PgPool) {
    let repository = PgAccountRepository::new(pool);
    let account = Account::register(profile("ada@example.com", "+44 2079460000"));
    repository.insert(&account).await.expect("insert succeeds");

    for typed in ["+44 2079460000", "+442079460000", "0044 20 7946 0000"] {
        let digits: PhoneDigits = typed.parse().expect("valid number");
        let found = repository
            .find_by_phone(&digits)
            .await
            .expect("query succeeds");
        assert_eq!(found.map(|found| found.id()), Some(account.id()), "{typed}");
    }

    let other: PhoneDigits = "+44 2079460001".parse().expect("valid number");
    assert!(
        repository
            .find_by_phone(&other)
            .await
            .expect("query succeeds")
            .is_none()
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn finds_the_owner_only(pool: PgPool) {
    let repository = PgAccountRepository::new(pool);
    repository
        .insert(&Account::register(profile(
            "ada@example.com",
            "+44 2079460000",
        )))
        .await
        .expect("insert succeeds");
    assert_eq!(repository.find_owner().await.expect("query succeeds"), None);

    let owner = Account::register_owner(profile("owner@example.com", "+237 690000000"));
    repository.insert(&owner).await.expect("insert succeeds");

    assert_eq!(
        repository.find_owner().await.expect("query succeeds"),
        Some(owner)
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = false)]
async fn the_users_become_accounts_without_loss(pool: PgPool) {
    // The database as it was before accounts: the first migration only.
    sqlx::raw_sql(include_str!(
        "../../../../../migrations/20240404211108_create_users_table.up.sql"
    ))
    .execute(&pool)
    .await
    .expect("first migration applies");
    sqlx::raw_sql(
        "INSERT INTO users (user_id, first_name, last_name, email, phone_number, jobs, birthdate, \
         country, city, is_superuser) VALUES \
         ('6d0f6d5e-0000-4000-8000-000000000001', 'Ada', 'Lovelace', 'owner@example.com', \
          '+44 2079460000', 'Developer', '1815-12-10', 'United Kingdom', 'London', TRUE), \
         ('6d0f6d5e-0000-4000-8000-000000000002', 'Alan', 'Turing', 'alan@example.com', \
          '+44 2079460001', 'Mathematician', '1912-06-23', 'United Kingdom', 'London', FALSE)",
    )
    .execute(&pool)
    .await
    .expect("users inserted");

    sqlx::migrate!("../../../../migrations")
        .run(&pool)
        .await
        .expect("every migration applies");

    let repository = PgAccountRepository::new(pool);
    let owner = repository
        .find_owner()
        .await
        .expect("query succeeds")
        .expect("the superuser became the owner");
    assert_eq!(
        owner.id().to_string(),
        "6d0f6d5e-0000-4000-8000-000000000001"
    );
    assert_eq!(owner.profile().name.last_name(), "Lovelace");
    let member = repository
        .find_by_email(&Email::parse("alan@example.com").expect("valid email"))
        .await
        .expect("query succeeds")
        .expect("the member is kept");
    assert!(!member.is_owner());
    assert_eq!(
        member
            .profile()
            .details
            .as_ref()
            .map(|details| details.job_title.as_str()),
        Some("Mathematician")
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_recruiter_is_kept_with_a_name_and_an_email_alone(pool: PgPool) {
    let repository = PgAccountRepository::new(pool);
    let recruiter = Account::register_recruiter(
        PersonName::new("Grace", "Hopper").expect("valid name"),
        Email::parse("grace@example.com").expect("valid email"),
        Language::English,
    );
    repository
        .insert(&recruiter)
        .await
        .expect("insert succeeds");
    repository
        .add_grant(recruiter.id(), Grant::Recruiter)
        .await
        .expect("a grant held already changes nothing");

    let found = repository
        .find(recruiter.id())
        .await
        .expect("query succeeds")
        .expect("account is found");

    assert_eq!(found.profile(), recruiter.profile());
    assert_eq!(found.language(), Language::English);
    assert_eq!(found.grants().collect::<Vec<_>>(), [Grant::Recruiter]);
}
