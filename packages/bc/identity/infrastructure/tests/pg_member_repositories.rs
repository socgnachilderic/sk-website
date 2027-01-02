//! Integration tests against a real PostgreSQL server (see
//! `pg_account_repository.rs`): members, from the sign-up to the day they
//! leave.

use chrono::{TimeDelta, Utc};
use identity_domain::access::{
    AccessRepository, Passkey, PasskeyId, PasskeyName, ProviderUser, Session, SignUp,
    SignUpRepository, StoredCredential,
};
use identity_domain::value_objects::{DisplayName, Email, PersonName};
use identity_domain::{Account, AccountRepository, Profile};
use identity_infrastructure::postgres::{
    PgAccessRepository, PgAccountRecords, PgAccountRepository, PgSignUpRepository,
};
use sk_kernel::{Language, Person, PersonalRecords};
use sqlx::PgPool;

fn email(address: &str) -> Email {
    Email::parse(address).expect("valid email")
}

fn name(last: &str) -> PersonName {
    PersonName::new("Grace", last).expect("valid name")
}

fn person(account: &Account) -> Person {
    let profile = account.profile();
    Person {
        account: *account.id().as_uuid(),
        first_name: profile.name.first_name().to_owned(),
        last_name: profile.name.last_name().to_owned(),
        shown_name: account.shown_name(),
        email: profile.email.to_string(),
    }
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_sign_up_waits_then_is_finished_once(pool: PgPool) {
    let sign_ups = PgSignUpRepository::new(pool);
    let now = Utc::now();
    let address = email(&format!("{}@example.com", "g".repeat(60)));
    let (_, by_email) = SignUp::open(address.clone(), Language::French, now);
    let (secret, opened) = SignUp::open(address.clone(), Language::English, now);
    let by_github = SignUp {
        first_name: Some("Grace".to_owned()),
        provider: Some(ProviderUser {
            provider: "github".to_owned(),
            subject: "42".to_owned(),
            username: "grace".to_owned(),
        }),
        ..opened
    };
    sign_ups.insert(&by_email).await.expect("kept");
    sign_ups.insert(&by_github).await.expect("kept");

    let found = sign_ups
        .find(secret.hash())
        .await
        .expect("read")
        .expect("found");
    assert_eq!(found.provider, by_github.provider);
    assert_eq!(found.language, Language::English);
    assert_eq!(
        sign_ups
            .count(&address, now - TimeDelta::hours(1))
            .await
            .expect("counted"),
        1,
        "only the links sent count"
    );

    assert!(sign_ups.finish(secret.hash(), now).await.expect("done"));
    assert!(!sign_ups.finish(secret.hash(), now).await.expect("done"));
    assert_eq!(
        sign_ups
            .erase_expired(now + TimeDelta::days(1))
            .await
            .expect("erased"),
        2
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_member_changes_reads_and_erases_their_account(pool: PgPool) {
    let accounts = PgAccountRepository::new(pool.clone());
    let access = PgAccessRepository::new(pool.clone());
    let records = PgAccountRecords::new(pool);
    let mut grace = Account::register_member(
        name("Hopper"),
        email("grace@example.com"),
        Language::English,
    );
    accounts.insert(&grace).await.expect("inserted");
    grace.describe(
        name("Murray"),
        Some(DisplayName::new("Amazing Grace").expect("valid name")),
        Language::French,
    );
    accounts.update(&grace).await.expect("updated");
    let stored = accounts
        .find(grace.id())
        .await
        .expect("read")
        .expect("found");
    assert_eq!(stored.shown_name(), "Amazing Grace");
    assert_eq!(stored.profile().name.last_name(), "Murray");
    assert_eq!(stored.language(), Language::French);

    let passkey = |name: &str| Passkey {
        id: PasskeyId::generate(),
        account: grace.id(),
        credential_id: name.as_bytes().to_vec(),
        name: PasskeyName::new(name).expect("valid name"),
        credential: StoredCredential("{}".to_owned()),
        created_at: Utc::now(),
        last_used_at: None,
    };
    let lost = passkey("Lost");
    access.insert_passkey(&lost).await.expect("inserted");
    access
        .insert_passkey(&passkey("Phone"))
        .await
        .expect("inserted");
    assert!(
        access
            .remove_passkey(grace.id(), lost.id)
            .await
            .expect("removed")
    );
    let (secret, session) = Session::open(grace.id(), Utc::now());
    access.insert_session(&session).await.expect("inserted");

    let person = person(&grace);
    let gathered = records.gather(&person).await.expect("gathered");
    assert_eq!(gathered["account"]["display_name"], "Amazing Grace");
    assert_eq!(gathered["account"]["has_password"], false);
    assert_eq!(gathered["passkeys"].as_array().map(Vec::len), Some(1));
    assert_eq!(gathered["sessions"].as_array().map(Vec::len), Some(1));

    records.erase(&person).await.expect("erased");
    records
        .erase(&person)
        .await
        .expect("nothing more the second time");
    assert!(accounts.find(grace.id()).await.expect("read").is_none());
    assert!(
        access
            .find_session(secret.hash())
            .await
            .expect("read")
            .is_none()
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn the_owner_is_never_erased(pool: PgPool) {
    let accounts = PgAccountRepository::new(pool.clone());
    let owner = Account::register_owner(Profile {
        name: name("Hopper"),
        email: email("owner@example.com"),
        phone_number: None,
        details: None,
    });
    accounts.insert(&owner).await.expect("inserted");

    PgAccountRecords::new(pool)
        .erase(&person(&owner))
        .await
        .expect("nothing done");

    assert!(accounts.find_owner().await.expect("read").is_some());
}
