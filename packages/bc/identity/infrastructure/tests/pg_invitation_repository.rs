//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default.

use chrono::{TimeDelta, Utc};
use identity_domain::access::{AccessRepository, LinkPurpose, LoginLink};
use identity_domain::invitation::{Invitation, InvitationState};
use identity_domain::value_objects::{Email, PersonName};
use identity_domain::{Account, AccountRepository, InvitationRepository};
use identity_infrastructure::postgres::{
    PgAccessRepository, PgAccountRepository, PgInvitationRepository,
};
use sk_kernel::Language;
use sqlx::PgPool;
use uuid::Uuid;

async fn recruiter(pool: &PgPool) -> Account {
    let account = Account::register_recruiter(
        PersonName::new("Grace", "Hopper").expect("valid name"),
        Email::parse("grace@example.com").expect("valid email"),
        Language::French,
    );
    PgAccountRepository::new(pool.clone())
        .insert(&account)
        .await
        .expect("inserted");
    account
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn an_invitation_reads_back_as_it_changes(pool: PgPool) {
    let account = recruiter(&pool).await;
    let repository = PgInvitationRepository::new(pool);
    let now = Utc::now();
    let resource = Uuid::new_v4();
    let mut invitation = Invitation::send(
        account.id(),
        resource,
        "Backend chez Acme",
        Some("Acme"),
        now + Invitation::DEFAULT_ACCESS,
        now,
    )
    .expect("an invitation");
    repository.save(&invitation).await.expect("saved");

    invitation.open(now);
    invitation.revoke(now);
    repository.save(&invitation).await.expect("saved again");

    let found = repository
        .of_account_to(account.id(), resource)
        .await
        .expect("read");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].state(now), InvitationState::Revoked);
    assert_eq!(found[0].company(), Some("Acme"));
    assert_eq!(repository.all().await.expect("read").len(), 1);
    assert_eq!(
        repository
            .of_account_to(account.id(), Uuid::new_v4())
            .await
            .expect("read"),
        []
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_link_keeps_its_target_and_recent_links_are_counted(pool: PgPool) {
    let account = recruiter(&pool).await;
    let access = PgAccessRepository::new(pool);
    let now = Utc::now();
    let target = Uuid::new_v4();
    let (secret, link) =
        LoginLink::issue_to(account.id(), LinkPurpose::Invitation, Some(target), now);
    access.insert_login_link(&link).await.expect("inserted");

    for _ in 0..2 {
        let (_, link) = LoginLink::issue(account.id(), LinkPurpose::SignIn, now);
        access.insert_login_link(&link).await.expect("inserted");
    }

    let found = access
        .find_login_link(secret.hash())
        .await
        .expect("read")
        .expect("found");
    let counted = access
        .count_login_links(account.id(), LinkPurpose::SignIn, now - TimeDelta::hours(1))
        .await
        .expect("counted");

    assert_eq!(found.target(), Some(target));
    assert_eq!(counted, 2);
}
