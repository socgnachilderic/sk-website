//! The owner invites recruiters to read a presentation; a recruiter signs
//! in with the link of the invitation, later with a link asked for by
//! email (or a passkey), and reads only what they were invited to, while
//! the access lasts.

mod clients;
mod dto;
mod invite;
mod links;
mod manage;
mod read;

pub use clients::{InviteClient, OpenClientAccount};
pub use dto::{InvitationAccess, InvitationDto, LinkPreview, OpenedLink, RecruiterInvitationDto};
pub use invite::{InviteRecruiter, ResendInvitation};
pub(crate) use links::{LINKS_PER_HOUR, mail_sign_in_link};
pub use links::{OpenLink, PreviewLink, SendSignInLink};
pub use manage::{ExtendInvitation, RevokeInvitation};
pub use read::{CheckInvitation, ListInvitations, MyInvitations};

use std::sync::Arc;

/// The invitation commands, over the accounts, what gives access to them,
/// the invitations and the service that sends links.
#[derive(Debug)]
pub struct InvitationCommandHandler<A, X, I, L> {
    accounts: Arc<A>,
    access: Arc<X>,
    invitations: Arc<I>,
    sender: Arc<L>,
}

impl<A, X, I, L> InvitationCommandHandler<A, X, I, L> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, invitations: Arc<I>, sender: Arc<L>) -> Self {
        Self {
            accounts,
            access,
            invitations,
            sender,
        }
    }
}

/// The invitation queries.
#[derive(Debug)]
pub struct InvitationQueryHandler<A, X, I> {
    accounts: Arc<A>,
    access: Arc<X>,
    invitations: Arc<I>,
}

impl<A, X, I> InvitationQueryHandler<A, X, I> {
    pub fn new(accounts: Arc<A>, access: Arc<X>, invitations: Arc<I>) -> Self {
        Self {
            accounts,
            access,
            invitations,
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, Utc};
    use identity_domain::Account;
    use identity_domain::access::{LinkPurpose, LoginLinkError, Secret};
    use sk_kernel::{Actor, CommandHandler, Grant, Language, QueryHandler};
    use uuid::Uuid;

    use super::*;
    use crate::IdentityError;
    use crate::testing::{
        InMemoryAccessRepository, InMemoryAccountRepository, InMemoryInvitations, RecordingLinks,
        profile,
    };

    type Commands = InvitationCommandHandler<
        InMemoryAccountRepository,
        InMemoryAccessRepository,
        InMemoryInvitations,
        RecordingLinks,
    >;
    type Queries = InvitationQueryHandler<
        InMemoryAccountRepository,
        InMemoryAccessRepository,
        InMemoryInvitations,
    >;

    struct World {
        commands: Commands,
        queries: Queries,
        accounts: Arc<InMemoryAccountRepository>,
        sent: Arc<RecordingLinks>,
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
        let invitations = Arc::new(InMemoryInvitations::default());
        let sent = Arc::new(RecordingLinks::default());
        World {
            commands: InvitationCommandHandler::new(
                accounts.clone(),
                access.clone(),
                invitations.clone(),
                sent.clone(),
            ),
            queries: InvitationQueryHandler::new(accounts.clone(), access, invitations),
            accounts,
            sent,
            owner: actor,
        }
    }

    fn invite(actor: Actor, email: &str, resource: Uuid) -> InviteRecruiter {
        InviteRecruiter {
            actor,
            first_name: "Grace".to_owned(),
            last_name: "Hopper".to_owned(),
            email: email.to_owned(),
            company: Some("Acme".to_owned()),
            language: Language::English,
            resource,
            label: "Backend at Acme".to_owned(),
            access_until: None,
        }
    }

    fn secret(message: &str) -> Secret {
        Secret::parse(message).expect("a secret")
    }

    async fn reader(world: &World, email: &str) -> Uuid {
        let email = identity_domain::value_objects::Email::parse(email).expect("an email");
        let account =
            identity_domain::AccountRepository::find_by_email(world.accounts.as_ref(), &email)
                .await
                .expect("read")
                .expect("registered");
        *account.id().as_uuid()
    }

    async fn access(world: &World, account: Uuid, resource: Uuid) -> InvitationAccess {
        world
            .queries
            .handle(CheckInvitation { account, resource })
            .await
            .expect("checked")
    }

    #[tokio::test]
    async fn only_the_owner_invites() {
        let world = world();
        let recruiter = Actor::Account {
            id: Uuid::new_v4(),
            grants: vec![Grant::Recruiter],
        };

        let refused = world
            .commands
            .handle(invite(recruiter, "grace@example.com", Uuid::new_v4()))
            .await;
        let owner_invited = world
            .commands
            .handle(invite(
                world.owner.clone(),
                "owner@example.com",
                Uuid::new_v4(),
            ))
            .await;

        assert!(matches!(refused, Err(IdentityError::AccessDenied(_))));
        assert!(matches!(owner_invited, Err(IdentityError::OwnerInvited)));
        assert_eq!(world.sent.invitations(), []);
    }

    #[tokio::test]
    async fn the_invitation_link_signs_the_recruiter_in_once() {
        let world = world();
        let resource = Uuid::new_v4();

        let invited = world
            .commands
            .handle(invite(world.owner.clone(), "grace@example.com", resource))
            .await
            .expect("invited");

        assert_eq!(invited.state, "sent");
        let message = &world.sent.invitations()[0];
        assert_eq!(message.recruiter, "Grace");
        assert_eq!(message.owner, "Ada Lovelace");
        assert_eq!(message.link_valid_for_days, 14);
        let link = secret(&message.secret);
        let preview = world
            .queries
            .handle(PreviewLink { link: link.clone() })
            .await
            .expect("previewed");
        assert_eq!(preview.purpose, LinkPurpose::Invitation);
        assert_eq!(preview.target, Some(resource));

        let opened = world
            .commands
            .handle(OpenLink { link: link.clone() })
            .await
            .expect("opened");
        let again = world.commands.handle(OpenLink { link }).await;

        assert_eq!(opened.target, Some(resource));
        assert_eq!(opened.language, Language::English);
        assert!(matches!(
            again,
            Err(IdentityError::Link(LoginLinkError::Used))
        ));
        let listed = world
            .queries
            .handle(ListInvitations {
                actor: world.owner.clone(),
                resources: Some(vec![resource]),
            })
            .await
            .expect("listed");
        assert_eq!(listed[0].state, "opened");
        assert_eq!(listed[0].company.as_deref(), Some("Acme"));
    }

    #[tokio::test]
    async fn a_person_keeps_one_account_and_reads_only_their_invitations() {
        let world = world();
        let (first, second) = (Uuid::new_v4(), Uuid::new_v4());

        for resource in [first, second] {
            world
                .commands
                .handle(invite(world.owner.clone(), "grace@example.com", resource))
                .await
                .expect("invited");
        }

        let grace = reader(&world, "grace@example.com").await;

        assert_eq!(world.accounts.len(), 2, "the owner and one recruiter");
        assert_eq!(
            access(&world, grace, first).await,
            InvitationAccess::Granted
        );
        assert_eq!(
            access(&world, grace, Uuid::new_v4()).await,
            InvitationAccess::None
        );
        assert_eq!(
            access(&world, Uuid::new_v4(), first).await,
            InvitationAccess::None
        );
        let mine = world
            .queries
            .handle(MyInvitations {
                actor: Actor::Account {
                    id: grace,
                    grants: vec![Grant::Recruiter],
                },
            })
            .await
            .expect("listed");
        assert_eq!(mine.len(), 2);
    }

    #[tokio::test]
    async fn revoking_cuts_off_and_extending_restores() {
        let world = world();
        let resource = Uuid::new_v4();
        let invited = world
            .commands
            .handle(invite(world.owner.clone(), "grace@example.com", resource))
            .await
            .expect("invited");
        let grace = reader(&world, "grace@example.com").await;

        world
            .commands
            .handle(RevokeInvitation {
                actor: world.owner.clone(),
                id: invited.id.clone(),
            })
            .await
            .expect("revoked");
        assert_eq!(
            access(&world, grace, resource).await,
            InvitationAccess::Revoked
        );

        world
            .commands
            .handle(ExtendInvitation {
                actor: world.owner.clone(),
                id: invited.id,
                until: Utc::now() + TimeDelta::days(30),
            })
            .await
            .expect("extended");
        assert_eq!(
            access(&world, grace, resource).await,
            InvitationAccess::Granted
        );
    }

    #[tokio::test]
    async fn sign_in_links_go_to_recruiters_a_few_times_an_hour() {
        let world = world();
        world
            .commands
            .handle(invite(
                world.owner.clone(),
                "grace@example.com",
                Uuid::new_v4(),
            ))
            .await
            .expect("invited");
        let ask = |email: &str| SendSignInLink {
            email: email.to_owned(),
            to_client_space: false,
        };

        for _ in 0..5 {
            world
                .commands
                .handle(ask("grace@example.com"))
                .await
                .expect("asked");
        }

        world
            .commands
            .handle(ask("nobody@example.com"))
            .await
            .expect("asked");
        world
            .commands
            .handle(ask("owner@example.com"))
            .await
            .expect("asked");

        let links = world.sent.sign_in_links();
        assert_eq!(links.len(), 3);
        assert!(links.iter().all(|link| link.to == "grace@example.com"));
        let opened = world
            .commands
            .handle(OpenLink {
                link: secret(&links[0].secret),
            })
            .await
            .expect("opened");
        assert_eq!(opened.target, None);
    }

    #[tokio::test]
    async fn a_client_enters_by_the_link_and_comes_back_by_another() {
        let world = world();
        let account = world
            .commands
            .handle(OpenClientAccount {
                actor: world.owner.clone(),
                first_name: "Grace".to_owned(),
                last_name: "Hopper".to_owned(),
                email: "grace@example.com".to_owned(),
                language: Language::English,
            })
            .await
            .expect("opened");
        world
            .commands
            .handle(InviteClient {
                actor: world.owner.clone(),
                account,
                organisation: "Acme".to_owned(),
            })
            .await
            .expect("invited");

        let message = world.sent.client_invitations().remove(0);
        assert_eq!(message.organisation, "Acme");
        let link = Secret::parse(&message.secret).expect("a secret");
        let opened = world.commands.handle(OpenLink { link }).await.expect("in");
        assert!(opened.purpose.enters_client_space());

        world
            .commands
            .handle(SendSignInLink {
                email: "grace@example.com".to_owned(),
                to_client_space: true,
            })
            .await
            .expect("asked");
        let link = Secret::parse(&world.sent.sign_in_links()[0].secret).expect("a secret");
        let preview = world
            .queries
            .handle(PreviewLink { link })
            .await
            .expect("known");
        assert_eq!(preview.purpose, LinkPurpose::ClientSignIn);
    }

    #[tokio::test]
    async fn a_known_person_becomes_a_client_with_the_account_they_have() {
        let world = world();
        world
            .commands
            .handle(invite(
                world.owner.clone(),
                "grace@example.com",
                Uuid::new_v4(),
            ))
            .await
            .expect("invited");
        let recruiter = reader(&world, "grace@example.com").await;
        let open = |actor: Actor, email: &str| OpenClientAccount {
            actor,
            first_name: "G.".to_owned(),
            last_name: "H.".to_owned(),
            email: email.to_owned(),
            language: Language::French,
        };

        // A client's link is not sent to someone who is only a recruiter.
        world
            .commands
            .handle(SendSignInLink {
                email: "grace@example.com".to_owned(),
                to_client_space: true,
            })
            .await
            .expect("asked");
        assert_eq!(world.sent.sign_in_links().len(), 0);

        let account = world
            .commands
            .handle(open(world.owner.clone(), "grace@example.com"))
            .await
            .expect("opened");
        assert_eq!(account, recruiter);

        assert!(matches!(
            world
                .commands
                .handle(open(world.owner.clone(), "owner@example.com"))
                .await,
            Err(IdentityError::OwnerInvited)
        ));
        let someone = Actor::Account {
            id: recruiter,
            grants: vec![Grant::Recruiter],
        };
        assert!(matches!(
            world
                .commands
                .handle(open(someone, "ada@example.com"))
                .await,
            Err(IdentityError::AccessDenied(_))
        ));
    }
}
