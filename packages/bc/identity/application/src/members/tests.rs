use std::sync::Arc;

use identity_domain::access::Secret;
use identity_domain::{Account, AccountRepository};
use sk_kernel::{Actor, CommandHandler, Grant, Language, QueryHandler};

use super::*;
use crate::IdentityError;
use crate::ports::SocialAnswer;
use crate::queries::{AccessQueryHandler, Authenticate};
use crate::testing::{
    FakeSocial, InMemoryAccessRepository, InMemoryAccountRepository, InMemoryRecords,
    InMemorySignUps, RecordingLinks, profile,
};

async fn run<H: CommandHandler<C>, C>(handler: &H, command: C) -> Result<H::Output, H::Error> {
    handler.handle(command).await
}

async fn read<H: QueryHandler<Q>, Q>(handler: &H, query: Q) -> Result<H::Output, H::Error> {
    handler.handle(query).await
}

struct World {
    membership: MembershipHandler<
        InMemoryAccountRepository,
        InMemoryAccessRepository,
        InMemorySignUps,
        FakeSocial,
        RecordingLinks,
    >,
    account: AccountHandler<InMemoryAccountRepository, InMemoryAccessRepository, InMemoryRecords>,
    sessions: AccessQueryHandler<InMemoryAccountRepository, InMemoryAccessRepository>,
    accounts: Arc<InMemoryAccountRepository>,
    sent: Arc<RecordingLinks>,
    records: Arc<InMemoryRecords>,
    owner: Actor,
}

fn world() -> World {
    let owner = Account::register_owner(profile("owner@example.com"));
    let actor = Actor::Account {
        id: *owner.id().as_uuid(),
        grants: vec![Grant::Owner],
    };
    let accounts = Arc::new(InMemoryAccountRepository::with(vec![owner]));
    let access = Arc::new(InMemoryAccessRepository::default());
    let sent = Arc::new(RecordingLinks::default());
    let records = Arc::new(InMemoryRecords::default());
    World {
        membership: MembershipHandler::new(
            accounts.clone(),
            access.clone(),
            Arc::new(InMemorySignUps::default()),
            Arc::new(FakeSocial),
            sent.clone(),
        ),
        account: AccountHandler::new(accounts.clone(), access.clone(), records.clone()),
        sessions: AccessQueryHandler::new(accounts.clone(), access),
        accounts,
        sent,
        records,
        owner: actor,
    }
}

impl World {
    async fn ask(&self, email: &str) {
        run(
            &self.membership,
            AskToJoin {
                email: email.to_owned(),
                language: Language::French,
            },
        )
        .await
        .expect("asked");
    }

    /// Grace, a member by email.
    async fn grace(&self) -> Actor {
        self.ask("grace@example.com").await;
        let link = self.sent.sign_ups().last().expect("a link").secret.clone();
        let session = run(
            &self.membership,
            join(Secret::parse(&link).expect("a secret")),
        )
        .await
        .expect("joined");
        self.actor(&session.secret).await
    }

    async fn actor(&self, session: &str) -> Actor {
        self.sessions
            .handle(Authenticate {
                session: Secret::parse(session).ok(),
            })
            .await
            .expect("authenticated")
    }

    /// Comes back from the provider as `email`, `?email` when it is not sure.
    async fn enter(&self, email: &str) -> Result<Entered, IdentityError> {
        run(
            &self.membership,
            EnterWithProvider {
                answer: SocialAnswer {
                    code: email.to_owned(),
                    state: "state".to_owned(),
                },
                proof: Secret::generate(),
                language: Language::English,
            },
        )
        .await
    }
}

fn join(link: Secret) -> Join {
    Join {
        link,
        first_name: "Grace".to_owned(),
        last_name: "Hopper".to_owned(),
        language: Language::French,
    }
}

#[tokio::test]
async fn an_address_becomes_a_member_once_its_link_is_used() {
    let world = world();
    world.ask("Grace@example.com").await;
    let sent = world.sent.sign_ups();
    assert_eq!(sent.len(), 1);
    assert_eq!(world.accounts.len(), 1, "nothing exists before the proof");

    let link = Secret::parse(&sent[0].secret).expect("a secret");
    let preview = read(&world.membership, PreviewSignUp { link: link.clone() })
        .await
        .expect("a sign-up");
    assert_eq!(preview.email, "grace@example.com");

    let session = run(&world.membership, join(link.clone()))
        .await
        .expect("joined");
    let actor = world.actor(&session.secret).await;
    assert!(matches!(&actor, Actor::Account { grants, .. } if grants.is_empty()));
    assert!(run(&world.membership, join(link)).await.is_err());
    assert_eq!(world.accounts.len(), 2);
}

#[tokio::test]
async fn an_address_already_known_receives_a_sign_in_link() {
    let world = world();
    world.grace().await;

    world.ask("grace@example.com").await;
    world.ask("owner@example.com").await;

    assert_eq!(world.sent.sign_ups().len(), 1);
    assert_eq!(world.sent.sign_in_links().len(), 1);
}

#[tokio::test]
async fn links_are_not_sent_without_end() {
    let world = world();

    for _ in 0..5 {
        world.ask("grace@example.com").await;
    }

    assert_eq!(world.sent.sign_ups().len(), 3);
}

#[tokio::test]
async fn a_provider_leads_to_the_account_its_address_already_has() {
    let world = world();
    world.grace().await;

    let entered = world.enter("grace@example.com").await.expect("entered");

    assert!(matches!(entered, Entered::SignedIn { .. }));
    assert_eq!(world.accounts.len(), 2);
}

#[tokio::test]
async fn someone_new_from_a_provider_only_confirms_their_name() {
    let world = world();

    let Entered::SigningUp(sign_up) = world.enter("alan@example.com").await.expect("entered")
    else {
        panic!("Alan has no account yet");
    };

    let link = Secret::parse(&sign_up.secret).expect("a secret");
    let preview = read(&world.membership, PreviewSignUp { link: link.clone() })
        .await
        .expect("a sign-up");
    assert_eq!(preview.first_name.as_deref(), Some("Octo"));
    run(&world.membership, join(link)).await.expect("joined");

    // Known from now on, by the provider's own identifier.
    assert!(matches!(
        world.enter("alan@example.com").await,
        Ok(Entered::SignedIn { .. })
    ));
    assert_eq!(world.accounts.len(), 2);
}

#[tokio::test]
async fn two_sign_ups_of_one_address_make_one_account() {
    let world = world();
    world.ask("grace@example.com").await;

    let Entered::SigningUp(other) = world.enter("grace@example.com").await.expect("entered") else {
        panic!("Grace has no account yet");
    };

    let first = world.sent.sign_ups()[0].secret.clone();

    for secret in [first, other.secret] {
        run(
            &world.membership,
            join(Secret::parse(&secret).expect("a secret")),
        )
        .await
        .expect("joined");
    }

    assert_eq!(world.accounts.len(), 2);
}

#[tokio::test]
async fn an_address_only_claimed_opens_nothing() {
    let world = world();
    world.grace().await;

    for claimed in ["?grace@example.com", "?alan@example.com"] {
        let entered = world.enter(claimed).await.expect("answered");
        assert_eq!(entered, Entered::LinkSent);
    }

    // Each address gets the link that proves it, and nothing was linked.
    assert_eq!(world.sent.sign_in_links().len(), 1);
    assert_eq!(world.sent.sign_ups().len(), 2);
    assert_eq!(
        world.enter("?grace@example.com").await.expect("answered"),
        Entered::LinkSent
    );
    assert_eq!(world.accounts.len(), 2);
}

#[tokio::test]
async fn a_provider_never_opens_the_owner_s_account() {
    assert!(matches!(
        world().enter("owner@example.com").await,
        Err(IdentityError::NotForOwner)
    ));
}

#[tokio::test]
async fn a_member_tells_how_they_appear() {
    let world = world();
    let grace = world.grace().await;
    let update = |display_name: &str| UpdateProfile {
        actor: grace.clone(),
        first_name: "Grace".to_owned(),
        last_name: "Murray".to_owned(),
        display_name: display_name.to_owned(),
        language: Language::English,
    };

    run(&world.account, update("Amazing Grace"))
        .await
        .expect("updated");
    let profile = read(
        &world.account,
        GetMyProfile {
            actor: grace.clone(),
        },
    )
    .await
    .expect("read");
    assert_eq!(profile.display_name.as_deref(), Some("Amazing Grace"));
    assert_eq!(profile.last_name, "Murray");
    assert_eq!(profile.language, Language::English);
    assert_eq!(world.records.renamed(), ["Grace Murray"]);

    assert!(run(&world.account, update(&"a".repeat(41))).await.is_err());
    assert!(
        read(
            &world.account,
            GetMyProfile {
                actor: Actor::Visitor
            }
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn only_the_address_typed_deletes_an_account() {
    let world = world();
    let grace = world.grace().await;
    let delete = |actor: &Actor, email: &str| DeleteAccount {
        actor: actor.clone(),
        email: email.to_owned(),
    };

    assert!(matches!(
        run(&world.account, delete(&grace, "grace")).await,
        Err(IdentityError::NotConfirmed)
    ));
    assert_eq!(world.records.erased(), [""; 0]);

    run(&world.account, delete(&grace, " Grace@example.com"))
        .await
        .expect("deleted");
    assert_eq!(world.records.erased(), ["grace@example.com"]);
}

#[tokio::test]
async fn the_owner_s_account_is_never_deleted() {
    let world = world();

    let refused = run(
        &world.account,
        DeleteAccount {
            actor: world.owner.clone(),
            email: "owner@example.com".to_owned(),
        },
    )
    .await;

    assert!(matches!(refused, Err(IdentityError::NotForOwner)));
    assert_eq!(world.records.erased(), [""; 0]);
    assert!(world.accounts.find_owner().await.expect("read").is_some());
}
