//! The client use cases, and who may call them.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use chrono::{TimeDelta, Utc};
use client_domain::{Column, NewsTopic, Phase, ValidationError};
use sk_kernel::{Actor, CommandHandler, Grant, Language, QueryHandler};
use uuid::Uuid;

use crate::testing::{InMemoryAccounts, InMemoryClients, OWNER, OWNER_EMAIL, RecordingMailer};
use crate::*;

type Conversations =
    ConversationHandler<InMemoryClients, InMemoryClients, InMemoryClients, InMemoryClients>;
type Newsroom = NewsHandler<
    InMemoryClients,
    InMemoryClients,
    InMemoryClients,
    InMemoryClients,
    InMemoryAccounts,
    RecordingMailer,
>;

type Documents =
    DocumentHandler<InMemoryClients, InMemoryClients, InMemoryClients, InMemoryClients>;

type Feedbacks = FeedbackHandler<InMemoryClients, InMemoryClients, InMemoryClients>;

struct World {
    store: Arc<InMemoryClients>,
    accounts: Arc<InMemoryAccounts>,
    mailer: Arc<RecordingMailer>,
    commands:
        ClientCommandHandler<InMemoryClients, InMemoryClients, InMemoryAccounts, RecordingMailer>,
    queries: ClientQueryHandler<InMemoryClients, InMemoryClients>,
    projects: ProjectCommandHandler<InMemoryClients, InMemoryClients, InMemoryClients>,
    project_reads: ProjectQueryHandler<InMemoryClients, InMemoryClients, InMemoryClients>,
    boards: BoardHandler<InMemoryClients, InMemoryClients, InMemoryClients>,
    conversations: Conversations,
    news: Newsroom,
    documents: Documents,
    feedback: Feedbacks,
}

fn world() -> World {
    let store = Arc::new(InMemoryClients::default());
    let accounts = Arc::new(InMemoryAccounts::default());
    let mailer = Arc::new(RecordingMailer::default());
    World {
        commands: ClientCommandHandler::new(
            store.clone(),
            store.clone(),
            accounts.clone(),
            mailer.clone(),
        ),
        queries: ClientQueryHandler::new(store.clone(), store.clone()),
        projects: ProjectCommandHandler::new(store.clone(), store.clone(), store.clone()),
        project_reads: ProjectQueryHandler::new(store.clone(), store.clone(), store.clone()),
        boards: BoardHandler::new(store.clone(), store.clone(), store.clone()),
        conversations: ConversationHandler::new(
            store.clone(),
            store.clone(),
            store.clone(),
            store.clone(),
        ),
        documents: DocumentHandler::new(store.clone(), store.clone(), store.clone(), store.clone()),
        feedback: FeedbackHandler::new(store.clone(), store.clone(), store.clone()),
        news: NewsHandler::new(
            store.clone(),
            store.clone(),
            store.clone(),
            store.clone(),
            accounts.clone(),
            mailer.clone(),
        ),
        store,
        accounts,
        mailer,
    }
}

fn owner() -> Actor {
    Actor::Account {
        id: OWNER,
        grants: vec![Grant::Owner],
    }
}

fn person(email: &str) -> NewMember {
    NewMember {
        first_name: "Grace".to_owned(),
        last_name: "Hopper".to_owned(),
        email: email.to_owned(),
    }
}

fn need(email: &str) -> SendContactRequest {
    SendContactRequest {
        first_name: "Grace".to_owned(),
        last_name: "Hopper".to_owned(),
        email: email.to_owned(),
        company: Some("Acme".to_owned()),
        need: "We need a tool to follow our stock.".to_owned(),
        language: Language::English,
    }
}

impl World {
    async fn asked(&self, email: &str) -> String {
        self.commands.handle(need(email)).await.expect("asked");
        self.store
            .requests()
            .last()
            .expect("a request")
            .id()
            .to_string()
    }

    /// Opens an organisation with one member, and answers its identifier
    /// and the member signed in.
    async fn client(&self, name: &str, email: &str) -> (String, Actor) {
        let accepted = self
            .commands
            .handle(AcceptRequest {
                actor: owner(),
                id: self.asked(email).await,
                organisation: name.to_owned(),
                members: vec![person(email)],
            })
            .await
            .expect("accepted");
        (accepted.organisation, self.signed_in(email))
    }

    fn signed_in(&self, email: &str) -> Actor {
        Actor::Account {
            id: self.accounts.account(email),
            grants: vec![Grant::Client],
        }
    }

    async fn invite(
        &self,
        actor: Actor,
        organisation: &str,
        email: &str,
    ) -> Result<String, ClientError> {
        self.commands
            .handle(InviteMember {
                actor,
                organisation: organisation.to_owned(),
                member: person(email),
                language: Language::French,
            })
            .await
    }
}

#[tokio::test]
async fn a_request_reaches_the_owner_even_when_the_email_does_not() {
    let world = world();
    world.asked("grace@example.com").await;
    world.mailer.is_down.store(true, Ordering::Relaxed);
    world.asked("ada@example.com").await;

    let listed = world
        .queries
        .handle(ListContactRequests { actor: owner() })
        .await
        .expect("listed");

    assert_eq!(world.mailer.told_owner(), ["Grace Hopper"]);
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].state, "received");
}

#[tokio::test]
async fn an_address_asks_a_few_times_a_day() {
    let world = world();

    for _ in 0..3 {
        world.asked("grace@example.com").await;
    }

    assert!(matches!(
        world.commands.handle(need("Grace@example.com")).await,
        Err(ClientError::TooManyRequests)
    ));
    world.asked("ada@example.com").await;
}

#[tokio::test]
async fn accepting_opens_the_space_and_invites_everyone() {
    let world = world();
    let id = world.asked("grace@example.com").await;
    let accept = AcceptRequest {
        actor: owner(),
        id,
        organisation: "Acme".to_owned(),
        members: vec![person("grace@example.com"), person("ada@example.com")],
    };

    let accepted = world
        .commands
        .handle(accept.clone())
        .await
        .expect("accepted");

    assert_eq!(accepted.undelivered, [] as [String; 0]);
    assert_eq!(
        world.accounts.invited(),
        [
            ("grace@example.com".to_owned(), "Acme".to_owned()),
            ("ada@example.com".to_owned(), "Acme".to_owned())
        ]
    );
    assert_eq!(world.store.requests()[0].state().code(), "accepted");
    assert!(matches!(
        world.commands.handle(accept).await,
        Err(ClientError::Invalid(ValidationError::AlreadyAnswered))
    ));
}

#[tokio::test]
async fn a_space_opens_even_when_an_invitation_does_not_leave() {
    let world = world();
    let id = world.asked("grace@example.com").await;
    world.accounts.mail_is_down.store(true, Ordering::Relaxed);

    let accepted = world
        .commands
        .handle(AcceptRequest {
            actor: owner(),
            id,
            organisation: "Acme".to_owned(),
            members: vec![person("grace@example.com")],
        })
        .await
        .expect("accepted");
    assert_eq!(accepted.undelivered, ["grace@example.com"]);

    world.accounts.mail_is_down.store(false, Ordering::Relaxed);
    world
        .commands
        .handle(ResendMemberInvitation {
            actor: owner(),
            organisation: accepted.organisation,
            account: world.accounts.account("grace@example.com"),
        })
        .await
        .expect("sent again");
    assert_eq!(world.accounts.invited().len(), 1);
}

#[tokio::test]
async fn a_space_is_not_opened_for_nobody_nor_for_the_owner() {
    let world = world();
    let id = world.asked("grace@example.com").await;
    let accept = |members| AcceptRequest {
        actor: owner(),
        id: id.clone(),
        organisation: "Acme".to_owned(),
        members,
    };

    assert!(matches!(
        world.commands.handle(accept(vec![])).await,
        Err(ClientError::NobodyInvited)
    ));
    assert!(matches!(
        world
            .commands
            .handle(accept(vec![person(OWNER_EMAIL)]))
            .await,
        Err(ClientError::OwnerInvited)
    ));
    assert_eq!(world.store.organisations(), []);
    assert_eq!(world.store.requests()[0].state().code(), "received");
}

#[tokio::test]
async fn declining_tells_the_prospect_before_it_is_written() {
    let world = world();
    let id = world.asked("grace@example.com").await;
    let decline = DeclineRequest {
        actor: owner(),
        id: id.clone(),
        tell: true,
        note: Some("  ".to_owned()),
    };

    world.mailer.is_down.store(true, Ordering::Relaxed);
    assert!(matches!(
        world.commands.handle(decline.clone()).await,
        Err(ClientError::Undelivered(_))
    ));
    assert_eq!(world.store.requests()[0].state().code(), "received");

    world.mailer.is_down.store(false, Ordering::Relaxed);
    world.commands.handle(decline).await.expect("declined");
    assert_eq!(world.mailer.declined()[0].to, "grace@example.com");
    assert_eq!(world.mailer.declined()[0].note, None);
    assert_eq!(world.store.requests()[0].state().code(), "declined");
}

#[tokio::test]
async fn an_unwanted_message_is_declined_without_an_answer() {
    let world = world();
    let id = world.asked("spam@example.com").await;

    world
        .commands
        .handle(DeclineRequest {
            actor: owner(),
            id,
            tell: false,
            note: None,
        })
        .await
        .expect("declined");

    assert_eq!(world.mailer.declined().len(), 0);
}

#[tokio::test]
async fn a_member_invites_a_colleague_into_the_same_organisation() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;

    world
        .invite(grace, &acme, "ada@example.com")
        .await
        .expect("invited");

    let mine = world
        .queries
        .handle(MyOrganisations {
            actor: world.signed_in("ada@example.com"),
        })
        .await
        .expect("listed");
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].id, acme);
    assert_eq!(mine[0].members.len(), 2);
}

#[tokio::test]
async fn a_client_never_reaches_another_organisation() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let (globex, _) = world.client("Globex", "hank@example.com").await;
    let hank = world.accounts.account("hank@example.com");
    let unknown = Uuid::new_v4().to_string();

    // Someone else's answers as one that does not exist.
    for id in [&globex, &unknown] {
        assert!(matches!(
            world
                .queries
                .handle(GetOrganisation {
                    actor: grace.clone(),
                    id: id.clone(),
                })
                .await,
            Err(ClientError::UnknownOrganisation)
        ));
        assert!(matches!(
            world.invite(grace.clone(), id, "ada@example.com").await,
            Err(ClientError::UnknownOrganisation)
        ));
    }

    let mine = world
        .queries
        .handle(MyOrganisations {
            actor: grace.clone(),
        })
        .await
        .expect("listed");
    assert_eq!(mine.iter().map(|one| &one.id).collect::<Vec<_>>(), [&acme]);

    // What only the owner does is refused, in one's own organisation too.
    for (organisation, account) in [(&globex, hank), (&acme, hank)] {
        assert!(matches!(
            world
                .commands
                .handle(RemoveMember {
                    actor: grace.clone(),
                    organisation: organisation.clone(),
                    account,
                })
                .await,
            Err(ClientError::Denied(_))
        ));
        assert!(matches!(
            world
                .commands
                .handle(ResendMemberInvitation {
                    actor: grace.clone(),
                    organisation: organisation.clone(),
                    account,
                })
                .await,
            Err(ClientError::Denied(_))
        ));
    }

    assert_eq!(world.store.organisations()[1].members().len(), 1);
}

#[tokio::test]
async fn only_the_owner_reads_and_answers_the_requests() {
    let world = world();
    let (_, grace) = world.client("Acme", "grace@example.com").await;
    let id = world.asked("ada@example.com").await;

    for actor in [Actor::Visitor, grace] {
        assert!(
            world
                .queries
                .handle(ListContactRequests {
                    actor: actor.clone()
                })
                .await
                .is_err()
        );
        assert!(
            world
                .queries
                .handle(ListOrganisations {
                    actor: actor.clone()
                })
                .await
                .is_err()
        );
        assert!(
            world
                .commands
                .handle(AcceptRequest {
                    actor: actor.clone(),
                    id: id.clone(),
                    organisation: "Mine".to_owned(),
                    members: vec![person("ada@example.com")],
                })
                .await
                .is_err()
        );
        assert!(
            world
                .commands
                .handle(DeclineRequest {
                    actor,
                    id: id.clone(),
                    tell: true,
                    note: None,
                })
                .await
                .is_err()
        );
    }

    assert_eq!(world.store.organisations().len(), 1);
    assert_eq!(world.mailer.declined().len(), 0);
}

#[tokio::test]
async fn a_member_taken_out_sees_nothing_any_more() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;

    world
        .commands
        .handle(RemoveMember {
            actor: owner(),
            organisation: acme.clone(),
            account: world.accounts.account("grace@example.com"),
        })
        .await
        .expect("removed");

    assert!(matches!(
        world
            .queries
            .handle(GetOrganisation {
                actor: grace,
                id: acme
            })
            .await,
        Err(ClientError::UnknownOrganisation)
    ));
}

#[tokio::test]
async fn a_request_that_led_to_nothing_is_erased_after_a_year() {
    let world = world();
    world.client("Acme", "grace@example.com").await;
    world.asked("ada@example.com").await;
    let erase = |days| EraseOldRequests {
        now: Utc::now() + TimeDelta::days(days),
    };

    assert_eq!(world.commands.handle(erase(300)).await.expect("run"), 0);
    assert_eq!(world.commands.handle(erase(366)).await.expect("run"), 1);
    assert_eq!(world.store.requests()[0].state().code(), "accepted");
}

impl World {
    async fn project(&self, organisation: &str) -> ProjectDto {
        self.projects
            .handle(OpenProject {
                actor: owner(),
                organisation: organisation.to_owned(),
                name: "Stock".to_owned(),
                summary: None,
                phase: Phase::Needs,
            })
            .await
            .expect("opened")
    }

    async fn step(
        &self,
        actor: Actor,
        project: &ProjectDto,
        step: Step,
    ) -> Result<String, ClientError> {
        self.projects
            .handle(MoveProject {
                actor,
                project: project.id.clone(),
                step,
            })
            .await
    }

    async fn seen(&self, actor: Actor, id: &str) -> Result<ProjectDto, ClientError> {
        self.project_reads
            .handle(GetProject {
                actor,
                id: id.to_owned(),
            })
            .await
    }
}

fn specification() -> Step {
    Step::Submit(vec![DeliverableDto {
        title: "Specification".to_owned(),
        link: None,
    }])
}

#[tokio::test]
async fn a_phase_closes_when_a_member_approves_it_and_no_one_else() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    world
        .step(owner(), &project, specification())
        .await
        .expect("submitted");
    let answer = |actor: Actor, seen| AnswerPhase {
        actor,
        project: project.id.clone(),
        answer: Answer::Approve,
        seen,
    };
    let waiting = world.seen(grace.clone(), &project.id).await.expect("read");
    assert_eq!((waiting.stage, waiting.phase), ("submitted", Some("needs")));
    let seen = waiting.history.len();

    assert!(matches!(
        world.projects.handle(answer(owner(), seen)).await,
        Err(ClientError::UnknownMember)
    ));
    assert!(matches!(
        world.projects.handle(answer(grace.clone(), seen - 1)).await,
        Err(ClientError::Invalid(ValidationError::ChangedSince))
    ));
    world
        .projects
        .handle(answer(grace.clone(), seen))
        .await
        .expect("approved");

    let approved = world.seen(grace, &project.id).await.expect("read");
    let last = approved.history.last().expect("a line");
    assert_eq!((last.kind, last.phase), ("approved", Some("needs")));
    assert_eq!(last.client.as_deref(), Some("Grace Hopper"));
    assert_eq!(approved.phases[0].approved_at, Some(last.at));
    assert_eq!(approved.suggested, "analysis");
}

#[tokio::test]
async fn a_member_leads_nothing() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;

    for step in [specification(), Step::Stop(None), Step::Resume] {
        assert!(matches!(
            world.step(grace.clone(), &project, step).await,
            Err(ClientError::Denied(_))
        ));
    }

    let remove = RemoveProject {
        actor: grace,
        project: project.id.clone(),
    };
    assert!(matches!(
        world.projects.handle(remove).await,
        Err(ClientError::Denied(_))
    ));
}

#[tokio::test]
async fn someone_else_s_project_does_not_exist() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let (_, ada) = world.client("Other", "ada@example.com").await;
    let project = world.project(&acme).await;

    assert!(matches!(
        world.seen(ada.clone(), &project.id).await,
        Err(ClientError::UnknownProject)
    ));
    assert!(matches!(
        world
            .projects
            .handle(AnswerPhase {
                actor: ada.clone(),
                project: project.id.clone(),
                answer: Answer::Approve,
                seen: 2,
            })
            .await,
        Err(ClientError::UnknownProject)
    ));
    assert!(world.seen(Actor::Visitor, &project.id).await.is_err());

    for (actor, count) in [(grace, 1), (ada, 0), (owner(), 1)] {
        let listed = world
            .project_reads
            .handle(ListProjects { actor })
            .await
            .expect("read");
        assert_eq!(listed.len(), count);
    }
}

#[tokio::test]
async fn a_resumed_project_tells_its_review() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;

    for step in [
        Step::Stop(Some("The budget".to_owned())),
        Step::Resume,
        Step::Review {
            findings: "Two pages were added".to_owned(),
            phase: Phase::Development,
        },
    ] {
        world.step(owner(), &project, step).await.expect("done");
    }

    let read = world.seen(grace, &project.id).await.expect("read");
    let told: Vec<_> = read
        .history
        .iter()
        .map(|event| (event.kind, event.note.as_deref()))
        .collect();
    assert_eq!(
        told,
        [
            ("opened", None),
            ("started", None),
            ("stopped", Some("The budget")),
            ("resumed", None),
            ("reviewed", Some("Two pages were added")),
            ("started", None),
        ]
    );
    assert_eq!(read.phase, Some("development"));
    assert_eq!(read.phases[0].standing, "interrupted");
}

impl World {
    async fn board(
        &self,
        actor: Actor,
        project: &ProjectDto,
        change: BoardChange,
    ) -> Result<BoardDto, ClientError> {
        let command = ChangeBoard {
            actor,
            project: project.id.clone(),
            change,
        };
        CommandHandler::handle(&self.boards, command).await
    }
}

fn add(title: &str) -> BoardChange {
    BoardChange::Add {
        title: title.to_owned(),
        note: None,
        column: Column::Todo,
    }
}

#[tokio::test]
async fn the_owner_arranges_the_tasks_of_a_project() {
    let world = world();
    let (acme, _) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    world
        .board(owner(), &project, add("Draw"))
        .await
        .expect("added");
    let board = world
        .board(owner(), &project, add("Build"))
        .await
        .expect("added");
    let build = board.columns[0][1].id.clone();

    let board = world
        .board(
            owner(),
            &project,
            BoardChange::Move {
                task: build.clone(),
                column: Column::Doing,
                place: 0,
            },
        )
        .await
        .expect("moved");

    assert_eq!(board.project, "Acme · Stock");
    assert_eq!(board.revision, 3);
    assert_eq!(board.columns[0].len(), 1);
    assert_eq!(board.columns[1][0].title, "Build");

    let gone = BoardChange::Remove { task: build };
    let board = world
        .board(owner(), &project, gone.clone())
        .await
        .expect("removed");
    assert_eq!(board.columns[1], []);
    assert!(matches!(
        world.board(owner(), &project, gone).await,
        Err(ClientError::Invalid(ValidationError::UnknownTask))
    ));
}

#[tokio::test]
async fn a_client_never_sees_the_board() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    let read = GetBoard {
        actor: grace.clone(),
        project: project.id.clone(),
    };

    assert!(matches!(
        QueryHandler::handle(&world.boards, read).await,
        Err(ClientError::Denied(_))
    ));
    assert!(matches!(
        world.board(grace, &project, add("Peek")).await,
        Err(ClientError::Denied(_))
    ));
}

impl World {
    async fn act<C>(
        &self,
        command: C,
    ) -> Result<<Conversations as CommandHandler<C>>::Output, ClientError>
    where
        Conversations: CommandHandler<C, Error = ClientError>,
    {
        CommandHandler::handle(&self.conversations, command).await
    }

    async fn ask<Q>(
        &self,
        query: Q,
    ) -> Result<<Conversations as QueryHandler<Q>>::Output, ClientError>
    where
        Conversations: QueryHandler<Q, Error = ClientError>,
    {
        QueryHandler::handle(&self.conversations, query).await
    }

    async fn say(&self, actor: Actor, project: &ProjectDto, text: &str) -> MessageDto {
        self.act(SendMessage {
            actor,
            project: project.id.clone(),
            text: text.to_owned(),
        })
        .await
        .expect("sent")
        .message
    }

    /// Lets `minutes` go by, sends what is due, and answers who was told of
    /// how many things.
    async fn told_after(&self, minutes: i64) -> Vec<(Uuid, usize)> {
        let now = Utc::now() + TimeDelta::minutes(minutes);
        self.news.handle(SendNews { now }).await.expect("a round");
        self.mailer
            .take_news()
            .iter()
            .map(|mail| (mail.reader.account(), mail.news.len()))
            .collect()
    }
}

#[tokio::test]
async fn a_thread_is_read_by_its_project_only_and_says_what_is_unread() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let (_, ada) = world.client("Other", "ada@example.com").await;
    let project = world.project(&acme).await;
    world.say(owner(), &project, "Hello Grace").await;
    let sent = world.say(grace.clone(), &project, " Hello ").await;
    assert_eq!((sent.text.as_str(), sent.mine), ("Hello", true));
    assert_eq!(sent.client.as_deref(), Some("Grace Hopper"));

    let read = |actor| ReadThread {
        actor,
        project: project.id.clone(),
        before: None,
    };
    let thread = world.ask(read(grace.clone())).await.expect("read");
    let mine: Vec<_> = thread.messages.iter().map(|message| message.mine).collect();
    assert_eq!(mine, [false, true]);
    assert!(!thread.more);
    assert!(matches!(
        world.ask(read(ada.clone())).await,
        Err(ClientError::UnknownProject)
    ));
    assert!(matches!(
        world
            .act(SendMessage {
                actor: ada,
                project: project.id.clone(),
                text: "Let me in".to_owned(),
            })
            .await,
        Err(ClientError::UnknownProject)
    ));

    let unread = |actor| CountUnread { actor };
    let before = world.ask(unread(grace.clone())).await.expect("counted");
    assert_eq!(before.get(&project.id), Some(&1));
    world
        .act(MarkRead {
            actor: grace.clone(),
            project: project.id.clone(),
            until: sent.at,
        })
        .await
        .expect("marked");
    assert!(world.ask(unread(grace)).await.expect("counted").is_empty());
}

#[tokio::test]
async fn the_history_tells_every_action_with_its_author() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    world.say(grace.clone(), &project, "Hello").await;
    world.say(grace.clone(), &project, "Anyone?").await;
    world
        .projects
        .handle(RenameProject {
            actor: owner(),
            project: project.id.clone(),
            name: "Stocks".to_owned(),
            summary: None,
        })
        .await
        .expect("renamed");
    world.say(owner(), &project, "Yes").await;

    let history = world
        .project_reads
        .handle(GetHistory {
            actor: grace,
            project: project.id.clone(),
        })
        .await
        .expect("read");
    let told: Vec<_> = history
        .iter()
        .map(|event| (event.kind, event.count, event.client.as_deref()))
        .collect();
    assert_eq!(
        told,
        [
            ("opened", 1, None),
            ("started", 1, None),
            ("message", 2, Some("Grace Hopper")),
            ("renamed", 1, None),
            ("message", 1, None),
        ]
    );
}

#[tokio::test]
async fn the_people_of_a_project_get_one_email_for_what_happened() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let account = world.accounts.account("grace@example.com");
    let project = world.project(&acme).await;
    world
        .step(owner(), &project, specification())
        .await
        .expect("submitted");
    world.say(owner(), &project, "It is ready").await;
    world.say(owner(), &project, "Tell me what you think").await;

    assert_eq!(world.told_after(1).await, []);
    // The opening, the deliverables, and two messages.
    assert_eq!(world.told_after(6).await, [(account, 4)]);
    assert_eq!(world.told_after(7).await, []);

    world.say(grace, &project, "I approve").await;
    assert_eq!(world.told_after(6).await, [(OWNER, 1)]);
}

#[tokio::test]
async fn an_email_that_does_not_leave_is_tried_again() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    world.told_after(6).await;
    world.say(grace, &project, "Hello").await;
    world.mailer.is_down.store(true, Ordering::Relaxed);
    let now = Utc::now() + TimeDelta::minutes(6);
    let round = world.news.handle(SendNews { now }).await.expect("a round");
    assert_eq!((round.sent, round.failed), (0, 1));

    world.mailer.is_down.store(false, Ordering::Relaxed);
    assert_eq!(world.told_after(7).await, [(OWNER, 1)]);
}

#[tokio::test]
async fn everyone_chooses_what_they_are_told_of() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let account = world.accounts.account("grace@example.com");
    let project = world.project(&acme).await;
    world
        .act(ChooseNews {
            actor: grace.clone(),
            wanted: vec![NewsTopic::Phases],
        })
        .await
        .expect("chosen");
    world.say(owner(), &project, "Hello").await;
    assert_eq!(world.told_after(6).await, [(account, 1)]);
    assert_eq!(
        world
            .ask(GetWantedNews { actor: grace })
            .await
            .expect("read"),
        [NewsTopic::Phases]
    );
    assert_eq!(
        world
            .ask(GetWantedNews { actor: owner() })
            .await
            .expect("read"),
        NewsTopic::ALL
    );
}

#[tokio::test]
async fn a_project_someone_wrote_about_is_not_removed() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    world.say(grace, &project, "Hello").await;

    assert!(matches!(
        world
            .projects
            .handle(RemoveProject {
                actor: owner(),
                project: project.id,
            })
            .await,
        Err(ClientError::Invalid(ValidationError::HasHistory))
    ));
}

impl World {
    async fn hand_over(
        &self,
        actor: Actor,
        project: &ProjectDto,
        document: Option<&DocumentDto>,
        file_name: &str,
        text: &str,
    ) -> Result<DocumentDto, ClientError> {
        CommandHandler::handle(
            &self.documents,
            DepositDocument {
                actor,
                project: project.id.clone(),
                document: document.map(|document| document.id.clone()),
                file_name: file_name.to_owned(),
                bytes: text.as_bytes().to_vec(),
            },
        )
        .await
        .map(|deposited| deposited.document)
    }

    async fn opened(
        &self,
        actor: Actor,
        project: &ProjectDto,
        document: &DocumentDto,
        version: usize,
    ) -> Result<OpenedFile, ClientError> {
        QueryHandler::handle(
            &self.documents,
            OpenDocument {
                actor,
                project: project.id.clone(),
                document: document.id.clone(),
                version,
            },
        )
        .await
    }
}

#[tokio::test]
async fn a_document_handed_over_again_becomes_a_new_version() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    let first = world
        .hand_over(owner(), &project, None, "Minutes.txt", "one")
        .await
        .expect("kept");
    let same_name = world
        .hand_over(grace.clone(), &project, None, "minutes.txt", "two")
        .await
        .expect("kept");
    let named = world
        .hand_over(grace.clone(), &project, Some(&first), "Final.md", "three")
        .await
        .expect("kept");
    assert_eq!(same_name.id, first.id);
    assert_eq!((named.name.as_str(), named.versions.len()), ("Minutes", 3));
    world
        .hand_over(grace.clone(), &project, None, "Mock-up.txt", "other")
        .await
        .expect("kept");

    for (version, text, name) in [
        (1, "one", "Minutes.txt"),
        (2, "two", "Minutes (v2).txt"),
        (3, "three", "Minutes (v3).md"),
    ] {
        let file = world
            .opened(grace.clone(), &project, &first, version)
            .await
            .expect("opened");
        assert_eq!(
            (file.bytes.as_slice(), file.name.as_str()),
            (text.as_bytes(), name)
        );
    }

    let listed = QueryHandler::handle(
        &world.documents,
        ListDocuments {
            actor: grace,
            project: project.id.clone(),
        },
    )
    .await
    .expect("listed");
    let shelf: Vec<_> = listed
        .iter()
        .map(|document| document.name.as_str())
        .collect();
    assert_eq!(shelf, ["Mock-up", "Minutes"]);
}

#[tokio::test]
async fn a_document_opens_for_its_own_organisation_only() {
    let world = world();
    let (acme, _) = world.client("Acme", "grace@example.com").await;
    let (other, ada) = world.client("Other", "ada@example.com").await;
    let project = world.project(&acme).await;
    let own = world.project(&other).await;
    let document = world
        .hand_over(owner(), &project, None, "Quote.txt", "secret")
        .await
        .expect("kept");

    assert!(matches!(
        world.opened(ada.clone(), &project, &document, 1).await,
        Err(ClientError::UnknownProject)
    ));
    // Asked for through one's own project, it is not there either.
    assert!(matches!(
        world.opened(ada.clone(), &own, &document, 1).await,
        Err(ClientError::UnknownDocument)
    ));
    assert!(matches!(
        world
            .hand_over(ada.clone(), &own, Some(&document), "Quote.txt", "mine")
            .await,
        Err(ClientError::UnknownDocument)
    ));
    assert!(matches!(
        world
            .hand_over(ada, &project, None, "Quote.txt", "mine")
            .await,
        Err(ClientError::UnknownProject)
    ));
    assert!(matches!(
        world.opened(owner(), &project, &document, 2).await,
        Err(ClientError::UnknownDocument)
    ));
    assert!(matches!(
        world
            .hand_over(owner(), &project, None, "run.exe", "MZ")
            .await,
        Err(ClientError::Invalid(ValidationError::FileRefused))
    ));
}

#[tokio::test]
async fn a_document_handed_over_is_told_and_kept_in_the_history() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    world
        .hand_over(grace.clone(), &project, None, "Brief.txt", "one")
        .await
        .expect("kept");
    assert!(world.told_after(6).await.contains(&(OWNER, 1)));

    let history = world
        .project_reads
        .handle(GetHistory {
            actor: grace,
            project: project.id.clone(),
        })
        .await
        .expect("read");
    let last = history.last().expect("a line");
    assert_eq!(
        (last.kind, last.note.as_deref()),
        (EventDto::DOCUMENT, Some("Brief"))
    );
    assert!(matches!(
        world
            .projects
            .handle(RemoveProject {
                actor: owner(),
                project: project.id,
            })
            .await,
        Err(ClientError::Invalid(ValidationError::HasHistory))
    ));
}

fn feedback(actor: &Actor, project: &ProjectDto, agrees: bool) -> GiveFeedback {
    GiveFeedback {
        actor: actor.clone(),
        project: project.id.clone(),
        text: "Clear from end to end.".to_owned(),
        language: Language::English,
        agrees,
        shows_organisation: true,
    }
}

impl World {
    async fn does<C>(&self, command: C) -> Result<String, ClientError>
    where
        Feedbacks: CommandHandler<C, Output = String, Error = ClientError>,
    {
        CommandHandler::handle(&self.feedback, command).await
    }

    async fn learns<Q>(
        &self,
        query: Q,
    ) -> Result<<Feedbacks as QueryHandler<Q>>::Output, ClientError>
    where
        Feedbacks: QueryHandler<Q, Error = ClientError>,
    {
        QueryHandler::handle(&self.feedback, query).await
    }

    async fn said(&self, actor: &Actor, project: &ProjectDto) -> Vec<FeedbackDto> {
        self.learns(ReadFeedback {
            actor: actor.clone(),
            project: project.id.clone(),
        })
        .await
        .expect("read")
        .feedback
    }

    async fn testimonials(&self) -> Vec<TestimonialDto> {
        self.learns(ListTestimonials).await.expect("read")
    }
}

#[tokio::test]
async fn a_feedback_becomes_a_testimonial_with_its_author_s_agreement_only() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    world
        .does(feedback(&grace, &project, false))
        .await
        .expect("given");
    let id = world.said(&owner(), &project).await[0].id.clone();
    let show = |actor: Actor| ShowFeedback {
        actor,
        project: project.id.clone(),
        id: id.clone(),
        shown: true,
    };

    assert!(matches!(
        world.does(show(owner())).await,
        Err(ClientError::Invalid(ValidationError::NotAgreed))
    ));

    world
        .does(feedback(&grace, &project, true))
        .await
        .expect("agreed");
    assert!(matches!(
        world.does(show(grace.clone())).await,
        Err(ClientError::Denied(_))
    ));
    world.does(show(owner())).await.expect("shown");

    let shown = world.testimonials().await;
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].organisation.as_deref(), Some("Acme"));
    assert!(world.said(&owner(), &project).await[0].agreed_at.is_some());

    // Taken back, it leaves the site at once.
    world
        .does(feedback(&grace, &project, false))
        .await
        .expect("taken back");
    assert_eq!(world.testimonials().await, []);
    assert!(matches!(
        world.learns(GetTestimonial { id: id.clone() }).await,
        Err(ClientError::UnknownFeedback)
    ));
}

#[tokio::test]
async fn a_feedback_is_read_by_its_author_and_the_owner_only() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let (_, ada) = world.client("Other", "ada@example.com").await;
    let project = world.project(&acme).await;
    world
        .does(feedback(&grace, &project, true))
        .await
        .expect("given");

    assert_eq!(world.said(&grace, &project).await.len(), 1);
    assert!(matches!(
        world.does(feedback(&ada, &project, true)).await,
        Err(ClientError::UnknownProject)
    ));
    assert!(matches!(
        world.does(feedback(&owner(), &project, true)).await,
        Err(ClientError::UnknownMember)
    ));

    world
        .does(RemoveFeedback {
            actor: grace.clone(),
            project: project.id.clone(),
        })
        .await
        .expect("removed");
    assert_eq!(world.said(&grace, &project).await, []);
}

#[tokio::test]
async fn a_project_is_told_while_its_client_agrees() {
    let world = world();
    let (acme, grace) = world.client("Acme", "grace@example.com").await;
    let project = world.project(&acme).await;
    let answer = |actor: &Actor, agrees| AnswerStory {
        actor: actor.clone(),
        project: project.id.clone(),
        agrees,
        kept_private: vec!["Acme".to_owned(), String::new()],
    };
    let ask = || AskStory {
        actor: owner(),
        project: project.id.clone(),
    };
    let read = ReadStory {
        project: project.id.parse().expect("an identifier"),
    };

    assert!(matches!(
        world.does(answer(&grace, true)).await,
        Err(ClientError::UnknownProject)
    ));
    world.does(ask()).await.expect("asked");
    assert_eq!(world.learns(read).await.expect("read"), None);
    assert!(matches!(
        world.does(answer(&owner(), true)).await,
        Err(ClientError::UnknownMember)
    ));

    world.does(answer(&grace, true)).await.expect("agreed");
    world.does(ask()).await.expect("asked twice");
    assert_eq!(
        world.learns(read).await.expect("read"),
        Some(vec!["Acme".to_owned()]),
        "asking twice loses no agreement"
    );

    world.does(answer(&grace, false)).await.expect("declined");
    assert_eq!(world.learns(read).await.expect("read"), None);
}
