//! Against a real `PostgreSQL` server: ignored unless `DATABASE_URL` is set.

use chrono::{DurationRound, TimeDelta, Utc};
use discussion_domain::{
    Author, Comment, CommentText, Commenter, Deed, DiscussionRepository, Reason, Report, State,
    Target, TargetKind,
};
use discussion_infrastructure::postgres::{PgDiscussionRecords, PgDiscussionRepository};
use sk_kernel::{Language, Person, PersonalRecords};
use sqlx::PgPool;
use uuid::Uuid;

const GRACE: Uuid = Uuid::from_u128(7);
const TARGET: Target = Target {
    kind: TargetKind::Article,
    id: Uuid::from_u128(1),
};

fn comment(account: Uuid, answers: Option<&Comment>) -> Comment {
    Comment::write(
        TARGET,
        answers,
        Author {
            account,
            name: "Grace".to_owned(),
            is_owner: false,
        },
        CommentText::new("Hello `you`").expect("a text"),
        Language::English,
        State::Published,
        // PostgreSQL keeps microseconds.
        Utc::now()
            .duration_trunc(TimeDelta::microseconds(1))
            .expect("a moment"),
    )
}

fn report(comment: &Comment, by: Option<Uuid>) -> Report {
    Report {
        comment: comment.id(),
        by,
        reason: Reason::new("Rude").expect("a reason"),
        at: Utc::now(),
    }
}

fn grace() -> Person {
    Person {
        account: GRACE,
        first_name: "Grace".to_owned(),
        last_name: "Hopper".to_owned(),
        shown_name: "Amazing Grace".to_owned(),
        email: "grace@example.com".to_owned(),
    }
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_comment_is_read_back_as_it_was_written(pool: PgPool) {
    let discussions = PgDiscussionRepository::new(pool);
    let mut first = comment(GRACE, None);
    let answer = comment(Uuid::from_u128(8), Some(&first));
    discussions.save(&first).await.expect("saved");
    discussions.save(&answer).await.expect("saved");

    assert_eq!(
        discussions.about(TARGET).await.expect("read"),
        [first.clone(), answer.clone()]
    );
    assert_eq!(discussions.targets().await.expect("read"), [TARGET]);
    assert_eq!(
        discussions
            .written_since(GRACE, Utc::now() - TimeDelta::hours(1))
            .await
            .expect("read"),
        [first.written_at()]
    );

    first.decide(Deed::Hide).expect("hidden");
    first.remove();
    discussions.save(&first).await.expect("saved");
    assert_eq!(discussions.all().await.expect("read"), [answer]);

    // Its place stays as long as it is answered.
    let later = Utc::now() + TimeDelta::days(1);
    discussions.erase_empty(later).await.expect("erased");
    assert_eq!(
        discussions.find(first.id()).await.expect("read"),
        Some(first)
    );
    discussions.erase_about(TARGET).await.expect("erased");
    assert_eq!(discussions.targets().await.expect("read"), []);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn an_account_reports_a_comment_once(pool: PgPool) {
    let discussions = PgDiscussionRepository::new(pool);
    let comment = comment(GRACE, None);
    discussions.save(&comment).await.expect("saved");
    let reader = Some(Uuid::from_u128(8));

    for (by, is_first) in [(None, true), (reader, false), (reader, false)] {
        assert_eq!(
            discussions
                .report(&report(&comment, by))
                .await
                .expect("reported"),
            is_first
        );
    }

    assert_eq!(discussions.reports().await.expect("read").len(), 2);
    discussions.settle(comment.id()).await.expect("settled");
    assert_eq!(discussions.reports().await.expect("read"), []);
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn a_blocked_commenter_and_their_comments(pool: PgPool) {
    let discussions = PgDiscussionRepository::new(pool);
    let comment = comment(GRACE, None);
    discussions.save(&comment).await.expect("saved");
    assert_eq!(
        discussions.commenter(GRACE).await.expect("read"),
        Commenter::newcomer(GRACE)
    );
    let mut commenter = Commenter::newcomer(GRACE);
    commenter.blocked_at = Some(comment.written_at());
    discussions.save_commenter(&commenter).await.expect("saved");
    discussions.hide_all_by(GRACE).await.expect("hidden");

    assert_eq!(discussions.commenter(GRACE).await.expect("read"), commenter);
    assert_eq!(discussions.blocked().await.expect("read"), [GRACE]);
    let hidden = discussions.find(comment.id()).await.expect("read");
    assert_eq!(hidden.map(|hidden| hidden.state()), Some(State::Hidden));
}

#[ignore = "requires PostgreSQL: set DATABASE_URL"]
#[sqlx::test(migrations = "../../../../migrations")]
async fn someone_takes_their_words_with_them(pool: PgPool) {
    let discussions = PgDiscussionRepository::new(pool.clone());
    let records = PgDiscussionRecords::new(pool);
    let first = comment(GRACE, None);
    let answer = comment(Uuid::from_u128(8), Some(&first));
    discussions.save(&first).await.expect("saved");
    discussions.save(&answer).await.expect("saved");
    discussions
        .report(&report(&answer, Some(GRACE)))
        .await
        .expect("reported");

    records.rename(&grace()).await.expect("renamed");
    let renamed = discussions
        .find(first.id())
        .await
        .expect("read")
        .expect("a comment");
    assert_eq!(
        renamed.author().map(|author| author.name.as_str()),
        Some("Amazing Grace")
    );
    let gathered = records.gather(&grace()).await.expect("gathered");
    assert_eq!(gathered["comments"][0]["text"], "Hello `you`");
    assert_eq!(gathered["comments_reported"][0]["reason"], "Rude");

    records.erase(&grace()).await.expect("erased");
    records
        .erase(&grace())
        .await
        .expect("twice changes nothing");
    let left = discussions
        .find(first.id())
        .await
        .expect("read")
        .expect("its place");
    assert_eq!((left.author(), left.text()), (None, None));
    assert_eq!(
        discussions.find(answer.id()).await.expect("read"),
        Some(answer)
    );
}
