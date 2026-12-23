use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use identity_domain::invitation::Invitation;
use identity_domain::value_objects::{Email, PersonName};
use identity_domain::{Account, AccountRepository, InvitationRepository};
use sk_kernel::{Actor, CommandHandler, Grant, Language, QueryHandler, SearchIndex};
use uuid::Uuid;

use super::*;
use crate::IdentityError;
use crate::testing::{
    InMemoryAccountRepository, InMemoryInvitations, InMemorySearchIndex, profile,
};

type Commands =
    DirectoryCommandHandler<InMemoryAccountRepository, InMemoryInvitations, InMemorySearchIndex>;
type Queries =
    DirectoryQueryHandler<InMemoryAccountRepository, InMemoryInvitations, InMemorySearchIndex>;

struct World {
    commands: Commands,
    directory: Queries,
    accounts: Arc<InMemoryAccountRepository>,
    invitations: Arc<InMemoryInvitations>,
    index: Arc<InMemorySearchIndex>,
    owner: Actor,
}

fn world() -> World {
    let owner = Account::register_owner(profile("owner@example.com"));
    let actor = Actor::Account {
        id: *owner.id().as_uuid(),
        grants: vec![Grant::Owner],
    };
    let accounts = Arc::new(InMemoryAccountRepository::with(vec![owner]));
    let invitations = Arc::new(InMemoryInvitations::default());
    let index = Arc::new(InMemorySearchIndex::default());
    World {
        commands: DirectoryCommandHandler::new(
            accounts.clone(),
            invitations.clone(),
            index.clone(),
        ),
        directory: DirectoryQueryHandler::new(accounts.clone(), invitations.clone(), index.clone()),
        accounts,
        invitations,
        index,
        owner: actor,
    }
}

/// Registers a recruiter and invites them for `company`.
async fn invited(world: &World, first: &str, email: &str, company: Option<&str>) -> Uuid {
    let email = Email::parse(email).expect("an email");
    let known = world.accounts.find_by_email(&email).await.expect("read");

    let account = if let Some(account) = known {
        account
    } else {
        let name = PersonName::new(first, "Hopper").expect("a name");
        let account = Account::register_recruiter(name, email, Language::English);
        world.accounts.insert(&account).await.expect("inserted");
        account
    };

    let now = Utc::now();
    let invitation = Invitation::send(
        account.id(),
        Uuid::new_v4(),
        "Backend",
        company,
        now + TimeDelta::days(30),
        now,
    )
    .expect("an invitation");
    world.invitations.save(&invitation).await.expect("saved");
    *account.id().as_uuid()
}

async fn file(world: &World, account: Uuid, company: Option<&str>) {
    world
        .commands
        .handle(FileRecruiter {
            account,
            company: company.map(str::to_owned),
        })
        .await
        .expect("filed");
}

#[tokio::test]
async fn a_recruiter_filed_is_suggested_by_name_address_or_company() {
    let world = world();
    let grace = invited(&world, "Grace", "grace@initech.example", Some("Initech")).await;
    file(&world, grace, Some("Initech")).await;

    for text in ["gra", "HOPP", "initech", "grace@"] {
        let found = world
            .directory
            .handle(SuggestRecruiters {
                actor: world.owner.clone(),
                text: text.to_owned(),
            })
            .await
            .expect("suggested");
        assert_eq!(
            found,
            [RecruiterSuggestion {
                account: grace,
                first_name: "Grace".to_owned(),
                last_name: "Hopper".to_owned(),
                email: "grace@initech.example".to_owned(),
                company: Some("Initech".to_owned()),
            }],
            "{text}"
        );
    }

    let companies = world
        .directory
        .handle(SuggestCompanies {
            actor: world.owner.clone(),
            text: "ini".to_owned(),
        })
        .await
        .expect("suggested");
    assert_eq!(companies, ["Initech"]);
}

#[tokio::test]
async fn only_the_owner_is_suggested_anything_and_one_letter_finds_nothing() {
    let world = world();
    let grace = invited(&world, "Grace", "grace@initech.example", None).await;
    file(&world, grace, None).await;

    let recruiter = world
        .directory
        .handle(SuggestRecruiters {
            actor: Actor::Account {
                id: grace,
                grants: vec![Grant::Recruiter],
            },
            text: "grace".to_owned(),
        })
        .await;
    let one_letter = world
        .directory
        .handle(SuggestRecruiters {
            actor: world.owner.clone(),
            text: "g".to_owned(),
        })
        .await
        .expect("suggested");

    assert!(matches!(recruiter, Err(IdentityError::AccessDenied(_))));
    assert_eq!(one_letter, []);
    assert_eq!(world.index.titles(COMPANIES), Vec::<String>::new());
}

#[tokio::test]
async fn a_rebuild_files_every_recruiter_with_their_latest_company() {
    let world = world();
    invited(&world, "Grace", "grace@example.com", Some("Initech")).await;
    invited(&world, "Grace", "grace@example.com", Some("Globex")).await;
    invited(&world, "Ada", "ada@example.com", Some("globex")).await;
    world
        .index
        .upsert(vec![super::documents::company_document("Gone")])
        .await
        .expect("filed");

    let rebuilt = world
        .commands
        .handle(RebuildDirectory)
        .await
        .expect("rebuilt");

    assert_eq!(
        rebuilt,
        Rebuilt {
            recruiters: 2,
            companies: 2
        }
    );
    let mut companies = world.index.titles(COMPANIES);
    companies.sort();
    assert_eq!(companies, ["Globex", "Initech"]);
    let grace = world
        .directory
        .handle(SuggestRecruiters {
            actor: world.owner.clone(),
            text: "grace".to_owned(),
        })
        .await
        .expect("suggested");
    assert_eq!(grace[0].company.as_deref(), Some("Globex"));
}
