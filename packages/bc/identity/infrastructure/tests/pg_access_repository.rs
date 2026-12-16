//! Integration tests against a real PostgreSQL server (see
//! `pg_account_repository.rs`).

use chrono::{TimeDelta, Utc};
use identity_domain::access::{
    AccessRepository, LinkPurpose, LoginLink, Passkey, PasskeyId, PasskeyName, RecoveryCodes,
    Session, StoredCredential,
};
use identity_domain::value_objects::{Email, JobTitle, Location, PersonName};
use identity_domain::{Account, AccountRepository, Profile};
use identity_infrastructure::postgres::{PgAccessRepository, PgAccountRepository};
use sqlx::PgPool;

async fn owner(pool: &PgPool) -> Account {
    let owner = Account::register_owner(Profile {
        name: PersonName::new("Ada", "Lovelace").expect("valid name"),
        job_title: JobTitle::new("Developer").expect("valid job title"),
        birthdate: "1815-12-10".parse().expect("valid birthdate"),
        email: Email::parse("owner@example.com").expect("valid email"),
        phone_number: "+44 2079460000".parse().expect("valid phone number"),
        location: Location::new("United Kingdom", "London").expect("valid location"),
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
