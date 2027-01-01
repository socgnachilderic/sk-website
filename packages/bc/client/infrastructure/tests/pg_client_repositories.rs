//! Integration tests against a real PostgreSQL server. They need
//! `DATABASE_URL`, so they are ignored by default.

use chrono::{DateTime, TimeDelta, Utc};
use client_domain::{
    ActivityRepository, Agreement, Author, Board, BoardRepository, Column, ContactRequest,
    ContactRequestRepository, Deliverable, Document, DocumentRepository, Feedback, FeedbackAuthor,
    FeedbackRepository, FollowingRepository, KeptPrivate, Member, Message, MessageRepository, Need,
    News, NewsTopic, Note, Organisation, OrganisationRepository, Person, Phase, Project,
    ProjectRepository, Reader, RequestState, Saved, SentFile, StoryAgreement, StoryAnswer,
    StoryDecision, Task, TaskId, What,
};
use client_infrastructure::postgres::{
    PgActivityRepository, PgBoardRepository, PgClientRecords, PgContactRequestRepository,
    PgDocumentRepository, PgFeedbackRepository, PgFollowingRepository, PgMessageRepository,
    PgOrganisationRepository, PgProjectRepository,
};
use sk_kernel::{Language, PersonalRecords};
use sqlx::PgPool;
use uuid::Uuid;

/// A moment PostgreSQL keeps whole: it counts in microseconds.
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp_micros(Utc::now().timestamp_micros()).expect("a moment")
}

fn request(email: &str, at: DateTime<Utc>) -> ContactRequest {
    ContactRequest::receive(
        Person::new("Grace", "Hopper", email).expect("a person"),
        Some("Acme"),
        Need::new("We need a tool to follow our stock.").expect("a need"),
        Language::French,
        at,
    )
    .expect("a request")
}

/// The identity context's account a member belongs to.
async fn member(pool: &PgPool, email: &str) -> Member {
    let account = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO accounts (account_id, first_name, last_name, email, language) \
         VALUES ($1, 'Grace', 'Hopper', $2, 'fr')",
    )
    .bind(account)
    .bind(email)
    .execute(pool)
    .await
    .expect("an account");
    Member {
        account,
        person: Person::new("Grace", "Hopper", email).expect("a person"),
        invited_by: None,
        invited_at: now(),
    }
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn requests_are_kept_until_they_led_to_nothing_for_long(pool: PgPool) {
    let repository = PgContactRequestRepository::new(pool);
    let now = now();
    let recent = request("grace@example.com", now);
    let mut old = request("ada@example.com", now - TimeDelta::days(400));
    repository.save(&recent).await.expect("saved");
    old.decline(now).expect("declined");
    repository.save(&old).await.expect("saved");

    assert_eq!(
        repository.find(old.id()).await.expect("read"),
        Some(old.clone())
    );
    assert_eq!(repository.all().await.expect("read"), [recent.clone(), old]);
    let since = now - TimeDelta::days(1);
    assert_eq!(
        repository
            .count_from("grace@example.com", since)
            .await
            .expect("counted"),
        1
    );
    assert_eq!(
        repository
            .count_from("ada@example.com", since)
            .await
            .expect("counted"),
        0
    );
    assert_eq!(
        repository
            .erase_unaccepted(now - ContactRequest::KEPT)
            .await
            .expect("erased"),
        1
    );
    assert_eq!(repository.all().await.expect("read"), [recent]);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn an_organisation_is_read_with_its_own_members_only(pool: PgPool) {
    let organisations = PgOrganisationRepository::new(pool.clone());
    let requests = PgContactRequestRepository::new(pool.clone());
    let grace = member(&pool, "grace@example.com").await;
    let hank = member(&pool, "hank@example.com").await;
    let ada = member(&pool, "ada@example.com").await;
    let mut opened = Vec::new();

    for (name, first) in [("Globex", &hank), ("acme", &grace)] {
        let mut organisation = Organisation::open(name, now()).expect("an organisation");
        organisation.join(first.clone()).expect("joined");
        let mut request = request(first.person.email(), now());
        request.accept(organisation.id(), now()).expect("accepted");
        organisations
            .open_for(&organisation, &request)
            .await
            .expect("opened");
        assert!(matches!(
            requests
                .find(request.id())
                .await
                .expect("read")
                .expect("kept")
                .state(),
            RequestState::Accepted { organisation: Some(id), .. } if id == organisation.id()
        ));
        opened.push(organisation);
    }

    let acme = opened[1].id();
    organisations.add_member(acme, &ada).await.expect("added");

    let names = |list: Vec<Organisation>| {
        list.iter()
            .map(|one| one.name().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(organisations.all().await.expect("read")),
        ["acme", "Globex"]
    );
    assert_eq!(
        names(organisations.of_account(ada.account).await.expect("read")),
        ["acme"]
    );
    assert_eq!(
        organisations
            .find(acme)
            .await
            .expect("read")
            .expect("kept")
            .members(),
        [grace, ada.clone()]
    );

    organisations
        .remove_member(acme, ada.account)
        .await
        .expect("removed");
    assert_eq!(
        organisations.of_account(ada.account).await.expect("read"),
        []
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_project_keeps_its_whole_history_and_refuses_a_line_already_taken(pool: PgPool) {
    let organisations = PgOrganisationRepository::new(pool.clone());
    let projects = PgProjectRepository::new(pool.clone());
    let now = now();
    let mut acme = Organisation::open("Acme", now).expect("an organisation");
    let grace = member(&pool, "grace@example.com").await;
    acme.join(grace.clone()).expect("joined");
    organisations
        .open_for(&acme, &request("grace@example.com", now))
        .await
        .expect("opened");

    let mut project =
        Project::open(acme.id(), "Stock", Some("A tool"), Phase::Needs, now).expect("a project");
    assert_eq!(
        projects.save(&project, 0).await.expect("saved"),
        Saved::Kept
    );
    let same = project.clone();
    let known = project.history().len();
    let specification =
        Deliverable::new("Specification", Some("https://example.com")).expect("valid");
    project.submit(vec![specification], now).expect("submitted");
    let by = Author::Client {
        account: grace.account,
        name: grace.person.full_name(),
    };
    let seen = project.history().len();
    project.approve(by, seen, now).expect("approved");
    project
        .stop(Some(Note::new("A pause").expect("a note")), now)
        .expect("stopped");
    project.resume(now).expect("resumed");
    project
        .review(
            Note::new("As we left it").expect("a note"),
            Phase::Tests,
            now,
        )
        .expect("reviewed");
    assert_eq!(
        projects.save(&project, known).await.expect("saved"),
        Saved::Kept
    );
    assert_eq!(
        projects.find(project.id()).await.expect("read"),
        Some(project.clone())
    );

    // Someone who had read the project before cannot write over it.
    let mut outdated = same;
    outdated.stop(None, now).expect("stopped");
    assert_eq!(
        projects.save(&outdated, known).await.expect("refused"),
        Saved::Outdated
    );
    assert_eq!(
        projects.of_organisations(&[acme.id()]).await.expect("read"),
        [project.clone()]
    );

    projects.remove(project.id()).await.expect("removed");
    assert_eq!(projects.find(project.id()).await.expect("read"), None);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_board_keeps_the_order_of_its_tasks_and_refuses_an_older_one(pool: PgPool) {
    let organisations = PgOrganisationRepository::new(pool.clone());
    let projects = PgProjectRepository::new(pool.clone());
    let boards = PgBoardRepository::new(pool);
    let now = now();
    let acme = Organisation::open("Acme", now).expect("an organisation");
    organisations
        .open_for(&acme, &request("grace@example.com", now))
        .await
        .expect("opened");
    let project = Project::open(acme.id(), "Stock", None, Phase::Needs, now).expect("a project");
    projects.save(&project, 0).await.expect("saved");

    let mut board = boards.find(project.id()).await.expect("read");
    let outdated = board.clone();

    for title in ["a", "b", "c"] {
        let task = Task::new(TaskId::generate(), title, Some("why")).expect("a task");
        board.add(task, Column::Todo).expect("added");
    }

    let last = board.tasks(Column::Todo)[2].id();
    board.move_to(last, Column::Todo, 0).expect("moved");
    let first = board.tasks(Column::Todo)[1].id();
    board.move_to(first, Column::Done, 0).expect("moved");
    assert_eq!(boards.save(&board).await.expect("saved"), Saved::Kept);

    let kept: Board = boards.find(project.id()).await.expect("read");
    assert_eq!(kept.revision(), 1);

    for column in Column::ALL {
        assert_eq!(kept.tasks(column), board.tasks(column));
    }

    assert_eq!(
        boards.save(&outdated).await.expect("refused"),
        Saved::Outdated
    );
    assert_eq!(boards.save(&kept).await.expect("saved"), Saved::Kept);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_thread_tells_each_reader_what_is_new(pool: PgPool) {
    let grace = member(&pool, "grace@example.com").await;
    let owner = member(&pool, "owner@example.com").await.account;
    let stranger = member(&pool, "ada@example.com").await.account;
    let now = now();
    let mut acme = Organisation::open("Acme", now).expect("an organisation");
    let client = Author::Client {
        account: grace.account,
        name: grace.person.full_name(),
    };
    acme.join(grace.clone()).expect("joined");
    PgOrganisationRepository::new(pool.clone())
        .open_for(&acme, &request("grace@example.com", now))
        .await
        .expect("opened");
    let mut project =
        Project::open(acme.id(), "Stock", None, Phase::Needs, now).expect("a project");
    let projects = PgProjectRepository::new(pool.clone());
    projects.save(&project, 0).await.expect("saved");
    project
        .rename("Stocks", None, now + TimeDelta::seconds(5))
        .expect("renamed");
    projects.save(&project, 2).await.expect("saved");
    assert_eq!(
        projects.find(project.id()).await.expect("read"),
        Some(project.clone())
    );
    let just_before = now + TimeDelta::seconds(4);
    assert_eq!(
        projects.moved_since(just_before).await.expect("read").len(),
        1
    );
    assert_eq!(
        projects
            .moved_since(now + TimeDelta::seconds(5))
            .await
            .expect("read"),
        []
    );

    let messages = PgMessageRepository::new(pool.clone());
    let write = |by: &Author, text, seconds| {
        Message::write(by.clone(), text, now + TimeDelta::seconds(seconds)).expect("a message")
    };
    let sent = [
        write(&Author::Owner, "Hello", 1),
        write(&client, "Hello", 2),
        write(&Author::Owner, "Ready\nto read", 3),
    ];

    for message in &sent {
        messages.add(project.id(), message).await.expect("sent");
    }

    let page = |before, most| messages.page(project.id(), before, most);
    assert_eq!(page(None, 10).await.expect("read"), sent);
    assert_eq!(page(None, 2).await.expect("read"), sent[1..]);
    assert_eq!(page(Some(sent[2].at()), 1).await.expect("read"), sent[1..2]);
    let documents = PgDocumentRepository::new(pool.clone());
    let file = SentFile::check("Brief.txt", b"one".to_vec()).expect("a file");
    let at = |seconds| now + TimeDelta::seconds(seconds);
    let mut brief = Document::first(project.id(), &file, client.clone(), at(4));
    assert_eq!(documents.save(&brief).await.expect("saved"), Saved::Kept);
    let mut late = brief.clone();
    brief.renew(&file, Author::Owner, at(5));
    late.renew(&file, client.clone(), at(6));
    assert_eq!(documents.save(&brief).await.expect("saved"), Saved::Kept);
    assert_eq!(documents.save(&late).await.expect("read"), Saved::Outdated);
    let twin = Document::first(project.id(), &file, Author::Owner, at(7));
    assert_eq!(documents.save(&twin).await.expect("read"), Saved::Outdated);
    assert_eq!(
        documents.of_project(project.id()).await.expect("read"),
        [brief]
    );

    let activity = PgActivityRepository::new(pool.clone());
    let deposited = |by: &Author, version, seconds| News {
        at: at(seconds),
        by: by.clone(),
        what: What::Deposited {
            name: "Brief".to_owned(),
            version,
        },
    };
    let exchanged = [
        News::from(&sent[0]),
        News::from(&sent[1]),
        News::from(&sent[2]),
        deposited(&client, 1, 4),
        deposited(&Author::Owner, 2, 5),
    ];
    assert_eq!(
        activity.of_project(project.id()).await.expect("read"),
        exchanged
    );
    let lately: Vec<_> = exchanged[2..]
        .iter()
        .map(|news| (project.id(), news.clone()))
        .collect();
    assert_eq!(activity.since(sent[1].at()).await.expect("read"), lately);

    let following = PgFollowingRepository::new(pool);
    let reader = Reader::Client(grace.account);
    let messages = &messages;
    let unread = |reader| async move {
        messages
            .unread(reader)
            .await
            .expect("counted")
            .into_values()
            .sum::<usize>()
    };
    assert_eq!(unread(reader).await, 2);
    assert_eq!(unread(Reader::Owner(owner)).await, 1);
    assert_eq!(unread(Reader::Client(stranger)).await, 0);

    for until in [sent[2].at(), sent[0].at()] {
        following
            .mark_read(project.id(), grace.account, until)
            .await
            .expect("marked");
    }

    assert_eq!(
        following
            .read_until(project.id(), grace.account)
            .await
            .expect("read"),
        Some(sent[2].at())
    );
    assert_eq!(
        following
            .told_until(project.id(), grace.account)
            .await
            .expect("read"),
        None
    );
    assert_eq!(unread(reader).await, 0);

    assert_eq!(following.wanted(owner).await.expect("read"), NewsTopic::ALL);
    following
        .choose(owner, &[NewsTopic::Phases])
        .await
        .expect("chosen");
    assert_eq!(
        following.wanted(owner).await.expect("read"),
        [NewsTopic::Phases]
    );
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn whoever_leaves_takes_a_copy_and_their_name(pool: PgPool) {
    let grace = member(&pool, "grace@example.com").await;
    let now = now();
    let mut acme = Organisation::open("Acme", now).expect("an organisation");
    acme.join(grace.clone()).expect("joined");
    let organisations = PgOrganisationRepository::new(pool.clone());
    organisations
        .open_for(&acme, &request("Grace@example.com", now))
        .await
        .expect("opened");
    let project = Project::open(acme.id(), "Stock", None, Phase::Needs, now).expect("a project");
    PgProjectRepository::new(pool.clone())
        .save(&project, 0)
        .await
        .expect("saved");
    let client = Author::Client {
        account: grace.account,
        name: grace.person.full_name(),
    };
    let messages = PgMessageRepository::new(pool.clone());

    for (by, text) in [(client.clone(), "Hello"), (Author::Owner, "Welcome")] {
        let message = Message::write(by, text, now).expect("a message");
        messages.add(project.id(), &message).await.expect("sent");
    }

    let documents = PgDocumentRepository::new(pool.clone());
    let file = SentFile::check("Brief.txt", b"one".to_vec()).expect("a file");
    documents
        .save(&Document::first(project.id(), &file, client, now))
        .await
        .expect("saved");

    let feedback = PgFeedbackRepository::new(pool.clone());
    let said = Feedback::give(
        project.id(),
        FeedbackAuthor {
            account: grace.account,
            name: grace.person.full_name(),
        },
        "Clear from end to end.",
        Language::English,
        None,
        now,
    )
    .expect("a feedback");
    feedback.save(&said).await.expect("kept");

    let records = PgClientRecords::new(pool.clone());
    let person = sk_kernel::Person {
        account: grace.account,
        first_name: "Grace".to_owned(),
        last_name: "Murray".to_owned(),
        shown_name: "Grace Murray".to_owned(),
        email: "grace@example.com".to_owned(),
    };
    let count = |records: &sk_kernel::Records, share: &str| records[share].as_array().map(Vec::len);

    records.rename(&person).await.expect("renamed");
    let named = organisations.find(acme.id()).await.expect("read");
    assert_eq!(
        named.expect("found").members()[0].person.last_name(),
        "Murray"
    );

    let gathered = records.gather(&person).await.expect("gathered");
    assert_eq!(gathered["project_messages"][0]["text"], "Hello");
    assert_eq!(count(&gathered, "project_messages"), Some(1));
    assert_eq!(count(&gathered, "project_documents"), Some(1));
    assert_eq!(count(&gathered, "contact_requests"), Some(1));
    assert_eq!(count(&gathered, "feedback"), Some(1));
    let named = feedback.find(said.id()).await.expect("read");
    assert_eq!(named.expect("found").by().name, "Grace Murray");
    assert_eq!(gathered["organisations"][0]["name"], "Acme");

    records.erase(&person).await.expect("erased");
    let gathered = records.gather(&person).await.expect("gathered");
    assert!(
        gathered
            .values()
            .all(|share| share.as_array().is_some_and(Vec::is_empty)),
        "{gathered:?}"
    );
    let thread = messages
        .page(project.id(), None, 10)
        .await
        .expect("the thread stays");
    assert_eq!(thread.len(), 2);
    assert!(
        thread
            .iter()
            .any(|message| message.by() == &Author::erased())
    );
    let left = organisations.find(acme.id()).await.expect("read");
    assert_eq!(left.expect("found").members(), []);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn what_a_client_says_and_agrees_to_is_read_back(pool: PgPool) {
    let grace = member(&pool, "grace@example.com").await;
    let now = now();
    let mut acme = Organisation::open("Acme", now).expect("an organisation");
    acme.join(grace.clone()).expect("joined");
    PgOrganisationRepository::new(pool.clone())
        .open_for(&acme, &request("grace@example.com", now))
        .await
        .expect("opened");
    let project = Project::open(acme.id(), "Stock", None, Phase::Needs, now).expect("a project");
    PgProjectRepository::new(pool.clone())
        .save(&project, 0)
        .await
        .expect("saved");
    let repository = PgFeedbackRepository::new(pool.clone());
    let mut said = Feedback::give(
        project.id(),
        FeedbackAuthor {
            account: grace.account,
            name: grace.person.full_name(),
        },
        "Clear from end to end.",
        Language::French,
        Some(Agreement {
            at: now,
            organisation: Some("Acme".to_owned()),
        }),
        now,
    )
    .expect("a feedback");
    repository.save(&said).await.expect("kept");
    assert_eq!(repository.published().await.expect("read"), []);

    said.show(true, now).expect("agreed to");
    repository.save(&said).await.expect("kept");
    assert_eq!(repository.published().await.expect("read"), [said.clone()]);
    assert_eq!(
        repository.find(said.id()).await.expect("read"),
        Some(said.clone())
    );

    let mut story = StoryAgreement::ask(project.id(), now);
    repository.save_story(&story).await.expect("asked");
    assert_eq!(
        repository.story(project.id()).await.expect("read"),
        Some(story.clone())
    );
    story.answer(StoryAnswer {
        by: Author::Client {
            account: grace.account,
            name: grace.person.full_name(),
        },
        at: now,
        decision: StoryDecision::Agreed(
            KeptPrivate::new(["Acme".to_owned()]).expect("words to keep"),
        ),
    });
    repository.save_story(&story).await.expect("answered");
    assert_eq!(
        repository.story(project.id()).await.expect("read"),
        Some(story)
    );

    let told: Vec<_> = PgActivityRepository::new(pool)
        .of_project(project.id())
        .await
        .expect("read")
        .into_iter()
        .map(|news| news.what)
        .collect();
    assert!(told.contains(&What::GaveFeedback) && told.contains(&What::StoryAgreed));

    repository.remove(said.id()).await.expect("removed");
    assert_eq!(repository.of_project(project.id()).await.expect("read"), []);
}
