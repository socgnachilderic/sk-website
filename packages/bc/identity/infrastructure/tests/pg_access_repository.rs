//! Integration tests against a real PostgreSQL server (see
//! `pg_account_repository.rs`).

use chrono::{TimeDelta, Utc};
use identity_domain::access::{
    AccessRepository, Channel, LinkPurpose, LoginLink, OneTimeCode, Passkey, PasskeyId,
    PasskeyName, Password, ProviderLink, RecoveryCodes, Session, StoredCredential,
};
use identity_domain::value_objects::{Email, JobTitle, Location, PersonName};
use identity_domain::{Account, AccountRepository, PersonalDetails, Profile};
use identity_infrastructure::postgres::{PgAccessRepository, PgAccountRepository};
use sqlx::PgPool;

async fn owner(pool: &PgPool) -> Account {
    let owner = Account::register_owner(Profile {
        name: PersonName::new("Ada", "Lovelace").expect("valid name"),
        email: Email::parse("owner@example.com").expect("valid email"),
        phone_number: Some("+44 2079460000".parse().expect("valid phone number")),
        details: Some(PersonalDetails {
            job_title: JobTitle::new("Developer").expect("valid job title"),
            birthdate: "1815-12-10".parse().expect("valid birthdate"),
            location: Location::new("United Kingdom", "London").expect("valid location"),
        }),
    });
    PgAccountRepository::new(pool.clone())
        .insert(&owner)
        .await
        .expect("owner inserted");
    owner
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn keeps_passkeys_and_their_counters(pool: PgPool) {
    let owner = owner(&pool).await;
    let access = PgAccessRepository::new(pool);
    let passkey = Passkey {
        id: PasskeyId::generate(),
        account: owner.id(),
        credential_id: vec![1, 2, 3],
        name: PasskeyName::new("Phone").expect("valid name"),
        credential: StoredCredential(r#"{"counter":1}"#.to_owned()),
        created_at: Utc::now(),
        last_used_at: None,
    };
    access.insert_passkey(&passkey).await.expect("inserted");

    let updated = StoredCredential(r#"{"counter":2}"#.to_owned());
    access
        .passkey_used(passkey.id, Some(&updated), Utc::now())
        .await
        .expect("updated");

    let stored = access
        .passkeys_of(owner.id())
        .await
        .expect("query succeeds");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].credential_id, vec![1, 2, 3]);
    // PostgreSQL rewrites the JSON in its own spacing.
    assert_eq!(stored[0].credential.0.replace(' ', ""), updated.0);
    assert!(stored[0].last_used_at.is_some());
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_recovery_code_and_a_link_serve_once(pool: PgPool) {
    let owner = owner(&pool).await;
    let access = PgAccessRepository::new(pool);
    let codes = RecoveryCodes::generate();
    access
        .replace_recovery_codes(owner.id(), &codes.hashes(), Utc::now())
        .await
        .expect("codes stored");
    let code = codes.codes()[0].hash();

    assert_eq!(
        access
            .use_recovery_code(code, Utc::now())
            .await
            .expect("query"),
        Some(owner.id())
    );
    assert_eq!(
        access
            .use_recovery_code(code, Utc::now())
            .await
            .expect("query"),
        None
    );
    assert_eq!(
        access
            .unused_recovery_codes(owner.id())
            .await
            .expect("query"),
        9
    );

    let (secret, link) = LoginLink::issue(owner.id(), LinkPurpose::EnrolPasskey, Utc::now());
    access.insert_login_link(&link).await.expect("link stored");
    let found = access
        .find_login_link(secret.hash())
        .await
        .expect("query")
        .expect("link found");
    assert_eq!(
        (found.account(), found.purpose(), found.used_at()),
        (link.account(), link.purpose(), None)
    );
    // PostgreSQL keeps microseconds.
    assert!((found.expires_at() - link.expires_at()).abs() < TimeDelta::milliseconds(1));
    assert!(
        access
            .use_login_link(secret.hash(), Utc::now())
            .await
            .expect("query")
    );
    assert!(
        !access
            .use_login_link(secret.hash(), Utc::now())
            .await
            .expect("query")
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn sessions_open_and_close(pool: PgPool) {
    let owner = owner(&pool).await;
    let access = PgAccessRepository::new(pool);
    let (_, expired) = Session::open(
        owner.id(),
        Utc::now() - Session::LIFETIME - TimeDelta::hours(1),
    );
    access.insert_session(&expired).await.expect("stored");
    let (secret, session) = Session::open(owner.id(), Utc::now());
    access.insert_session(&session).await.expect("stored");

    let found = access.find_session(secret.hash()).await.expect("query");
    assert_eq!(found.map(|found| found.account()), Some(owner.id()));
    assert_eq!(
        access.find_session(expired.hash()).await.expect("query"),
        None,
        "swept"
    );

    access.delete_session(secret.hash()).await.expect("deleted");
    assert_eq!(
        access.find_session(secret.hash()).await.expect("query"),
        None
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_password_is_replaced_by_the_next(pool: PgPool) {
    let owner = owner(&pool).await;
    let access = PgAccessRepository::new(pool);
    assert!(
        access
            .password_of(owner.id())
            .await
            .expect("query")
            .is_none()
    );

    for typed in ["first password here", "second password here"] {
        let digest = Password::new(typed).expect("valid").hash();
        access
            .set_password(owner.id(), &digest, Utc::now())
            .await
            .expect("stored");
    }

    let stored = access
        .password_of(owner.id())
        .await
        .expect("query")
        .expect("a password");
    assert!(stored.verify("second password here"));
    assert!(!stored.verify("first password here"));
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_one_time_code_counts_attempts_and_serves_once(pool: PgPool) {
    let owner = owner(&pool).await;
    let access = PgAccessRepository::new(pool);
    let now = Utc::now();
    let (_, first) = OneTimeCode::issue(owner.id(), Channel::Email, now);
    let (digits, second) = OneTimeCode::issue(owner.id(), Channel::Phone, now);
    access.replace_one_time_code(&first).await.expect("stored");
    access
        .replace_one_time_code(&second)
        .await
        .expect("replaced");

    access
        .count_code_attempt(second.id())
        .await
        .expect("counted");
    let stored = access
        .latest_one_time_code(owner.id())
        .await
        .expect("query")
        .expect("a code");

    assert_eq!(stored.id(), second.id());
    assert_eq!(stored.channel(), Channel::Phone);
    assert_eq!(stored.attempts(), 1);
    assert_eq!(stored.check(&digits, now), Ok(()));
    assert!(
        access
            .use_one_time_code(second.id(), now)
            .await
            .expect("used")
    );
    assert!(
        !access
            .use_one_time_code(second.id(), now)
            .await
            .expect("query")
    );
    assert!(
        !access
            .use_one_time_code(first.id(), now)
            .await
            .expect("query")
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn an_account_is_linked_once_per_provider(pool: PgPool) {
    let owner = owner(&pool).await;
    let access = PgAccessRepository::new(pool);
    let first = ProviderLink::new(owner.id(), "casdoor", "a1", "ada").expect("valid link");
    let renamed =
        ProviderLink::new(owner.id(), "casdoor", "a1", "ada.lovelace").expect("valid link");

    access
        .save_provider_link(&first, Utc::now())
        .await
        .expect("saved");
    access
        .save_provider_link(&renamed, Utc::now())
        .await
        .expect("saved again");

    assert_eq!(
        access
            .provider_link(owner.id(), "casdoor")
            .await
            .expect("query succeeds"),
        Some(renamed)
    );
    assert_eq!(
        access
            .account_linked_to("casdoor", "a1")
            .await
            .expect("query succeeds"),
        Some(owner.id())
    );
    assert_eq!(
        access
            .account_linked_to("rauthy", "a1")
            .await
            .expect("query succeeds"),
        None
    );
}
