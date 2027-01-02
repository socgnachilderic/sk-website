use std::sync::Arc;

use chrono::Utc;
use discussion_domain::{Commenter, Deed, State, Target, TargetKind, ValidationError};
use sk_kernel::{
    AccessDenied, Actor, CommandHandler, Grant, Language, MemoryTrail, QueryHandler, Recorded,
};
use uuid::Uuid;

use crate::testing::{Host, InMemoryDiscussions};
use crate::{
    BlockCommenter, ChooseAnswerNews, CommentDto, CorrectComment, DecideComment,
    DiscussionCommandHandler, DiscussionDto, DiscussionError, DiscussionQueryHandler, ListComments,
    ModeratedDto, Notice, NoticeKind, ReadDiscussion, RemoveComment, ReportComment, Standing,
    TidyDiscussions, UnblockCommenter, WithdrawComment, WriteComment,
};

const ARTICLE: Target = Target {
    kind: TargetKind::Article,
    id: Uuid::from_u128(1000),
};

fn reader(id: u128) -> Actor {
    Actor::Account {
        id: Uuid::from_u128(id),
        grants: Vec::new(),
    }
}

fn owner() -> Actor {
    Actor::Account {
        id: Uuid::from_u128(1),
        grants: vec![Grant::Owner],
    }
}

struct Site {
    write: Recorded<DiscussionCommandHandler<InMemoryDiscussions, Host>, MemoryTrail>,
    read: DiscussionQueryHandler<InMemoryDiscussions, Host>,
    host: Arc<Host>,
    trail: Arc<MemoryTrail>,
}

impl Site {
    fn open() -> Self {
        let discussions = Arc::new(InMemoryDiscussions::default());
        let host = Arc::new(Host::default());
        host.articles.lock().expect("a lock").push(ARTICLE);
        let trail = Arc::new(MemoryTrail::default());
        Self {
            write: Recorded::new(
                DiscussionCommandHandler::new(discussions.clone(), host.clone()),
                trail.clone(),
            ),
            read: DiscussionQueryHandler::new(discussions, host.clone()),
            host,
            trail,
        }
    }

    async fn say(
        &self,
        actor: Actor,
        answers: Option<&str>,
        text: &str,
    ) -> Result<CommentDto, DiscussionError> {
        self.write
            .inner()
            .handle(WriteComment {
                actor,
                target: ARTICLE,
                answers: answers.map(str::to_owned),
                text: text.to_owned(),
                language: Language::English,
            })
            .await
    }

    async fn decide(&self, id: &str, deed: Deed) {
        self.write
            .handle(DecideComment {
                actor: owner(),
                id: id.to_owned(),
                deed,
            })
            .await
            .expect("decided");
    }

    /// A comment of `id`, accepted: they are trusted from then on.
    async fn accepted(&self, id: u128) -> String {
        let comment = self.say(reader(id), None, "Hello").await.expect("written");
        self.decide(&comment.id, Deed::Publish).await;
        self.host.told();
        comment.id
    }

    async fn read_by(&self, actor: Actor) -> DiscussionDto {
        self.read
            .handle(ReadDiscussion {
                actor,
                target: ARTICLE,
            })
            .await
            .expect("a discussion")
    }

    async fn listed(&self) -> Vec<ModeratedDto> {
        self.read
            .handle(ListComments {
                actor: owner(),
                language: Language::English,
            })
            .await
            .expect("a list")
    }
}

#[tokio::test]
async fn a_newcomers_first_comment_waits_and_the_next_do_not() {
    let site = Site::open();

    let first = site.say(reader(2), None, "Hello").await.expect("written");
    assert!(first.waiting);
    assert_eq!(site.host.told()[0].kind, NoticeKind::Waiting);
    assert_eq!(site.read_by(Actor::Visitor).await.threads, []);
    let mine = site.read_by(reader(2)).await;
    assert_eq!(mine.standing, Standing::Newcomer);
    assert!(mine.threads[0].comment.waiting);

    site.decide(&first.id, Deed::Publish).await;
    let next = site.say(reader(2), None, "Again").await.expect("written");
    assert!(!next.waiting);
    assert_eq!(site.read_by(reader(2)).await.standing, Standing::Trusted);
    assert_eq!(site.read_by(Actor::Visitor).await.threads.len(), 2);
    assert_eq!(site.trail.notes()[0].action, "published");
}

#[tokio::test]
async fn commenting_needs_an_account_something_published_and_a_sound_text() {
    let site = Site::open();

    assert!(matches!(
        site.say(Actor::Visitor, None, "Hello").await,
        Err(DiscussionError::Denied(AccessDenied::SignInRequired))
    ));
    assert!(matches!(
        site.say(reader(2), None, "<b>Hello</b>").await,
        Err(DiscussionError::Invalid(ValidationError::Markup(_)))
    ));
    assert!(matches!(
        site.say(reader(2), None, "$$\\broken$$").await,
        Err(DiscussionError::Figure(_))
    ));
    site.host.articles.lock().expect("a lock").clear();
    assert!(matches!(
        site.say(reader(2), None, "Hello").await,
        Err(DiscussionError::UnknownTarget)
    ));
}

#[tokio::test]
async fn the_eleventh_comment_of_the_hour_says_when_to_come_back() {
    let site = Site::open();

    for _ in 0..Commenter::MOST {
        site.say(reader(2), None, "Hello").await.expect("written");
        site.say(owner(), None, "Hello").await.expect("written");
    }

    let Err(DiscussionError::TooMany { again }) = site.say(reader(2), None, "Hello").await else {
        panic!("an eleventh comment within the hour");
    };

    assert!(again > Utc::now());
    site.say(owner(), None, "No limit for me")
        .await
        .expect("written");
}

#[tokio::test]
async fn an_answer_is_told_to_the_others_of_the_thread() {
    let site = Site::open();
    let first = site.accepted(2).await;
    site.accepted(3).await;

    let answer = site
        .say(reader(3), Some(&first), "Yes")
        .await
        .expect("answered");
    let told = |site: &Site| -> Vec<_> {
        let mut told: Vec<_> = site
            .host
            .told()
            .into_iter()
            .filter_map(|notice| match notice.kind {
                NoticeKind::Answered { to } => Some(to.as_u128()),
                _ => None,
            })
            .collect();
        told.sort_unstable();
        told
    };
    assert_eq!(told(&site), [2]);

    // An answer to an answer joins the thread.
    site.say(owner(), Some(&answer.id), "Thank you both")
        .await
        .expect("answered");
    assert_eq!(told(&site), [2, 3]);
    let threads = site.read_by(Actor::Visitor).await.threads;
    assert_eq!(threads[0].answers.len(), 2);
    assert!(threads[0].answers[1].by_owner);

    site.write
        .inner()
        .handle(ChooseAnswerNews {
            actor: reader(2),
            wanted: false,
        })
        .await
        .expect("chosen");
    site.say(reader(3), Some(&first), "You are welcome")
        .await
        .expect("answered");
    assert_eq!(told(&site), [1]);
}

#[tokio::test]
async fn an_author_alone_corrects_and_takes_back() {
    let site = Site::open();
    let id = site.accepted(2).await;
    let correct = |actor| {
        site.write.inner().handle(CorrectComment {
            actor,
            id: id.clone(),
            text: "Hello all".to_owned(),
        })
    };
    let withdraw = |actor| {
        site.write.inner().handle(WithdrawComment {
            actor,
            id: id.clone(),
        })
    };

    assert!(matches!(
        correct(reader(3)).await,
        Err(DiscussionError::UnknownComment)
    ));
    assert!(correct(reader(2)).await.expect("corrected").edited);
    let others = site.read_by(reader(3)).await.threads.remove(0).comment;
    assert!(others.edited && others.correction.is_none());

    assert!(matches!(
        withdraw(reader(3)).await,
        Err(DiscussionError::UnknownComment)
    ));
    site.say(owner(), Some(&id), "Welcome")
        .await
        .expect("answered");
    withdraw(reader(2)).await.expect("taken back");
    let thread = site.read_by(reader(2)).await.threads.remove(0);
    assert_eq!((thread.comment.body, thread.comment.author), (None, None));
    assert_eq!(thread.answers.len(), 1, "the answer keeps its place");
}

#[tokio::test]
async fn a_report_reaches_the_owner_once_and_ends_with_their_decision() {
    let site = Site::open();
    let id = site.accepted(2).await;

    for (actor, reason) in [(Actor::Visitor, "Rude"), (reader(3), "")] {
        site.write
            .inner()
            .handle(ReportComment {
                actor,
                id: id.clone(),
                reason: reason.to_owned(),
            })
            .await
            .expect("reported");
    }

    let told: Vec<Notice> = site.host.told();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].kind, NoticeKind::Reported("Rude".to_owned()));
    assert_eq!(site.listed().await[0].reports, ["Rude", ""]);

    site.decide(&id, Deed::Keep).await;
    assert_eq!(site.listed().await[0].reports, Vec::<String>::new());
    assert_eq!(site.read_by(Actor::Visitor).await.threads.len(), 1);
}

#[tokio::test]
async fn a_blocked_reader_writes_no_more_and_their_hidden_comments_are_not_read() {
    let site = Site::open();
    let id = site.accepted(2).await;
    let block = |actor, account| {
        site.write.handle(BlockCommenter {
            actor,
            account: Uuid::from_u128(account),
            hide_all: true,
        })
    };

    assert!(matches!(
        block(reader(3), 2).await,
        Err(DiscussionError::Denied(_))
    ));
    assert!(matches!(
        block(owner(), 1).await,
        Err(DiscussionError::OwnerBlocked)
    ));
    block(owner(), 2).await.expect("blocked");

    assert!(matches!(
        site.say(reader(2), None, "Hello").await,
        Err(DiscussionError::Blocked)
    ));
    let theirs = site.read_by(reader(2)).await;
    assert_eq!(theirs.standing, Standing::Blocked);
    assert_eq!(theirs.threads, []);
    let listed = site.listed().await;
    assert!(listed[0].author_blocked && listed[0].state == State::Hidden);

    site.write
        .handle(UnblockCommenter {
            actor: owner(),
            account: Uuid::from_u128(2),
        })
        .await
        .expect("unblocked");
    site.say(reader(2), None, "Sorry").await.expect("written");
    site.decide(&id, Deed::Publish).await;
    assert_eq!(site.read_by(Actor::Visitor).await.threads.len(), 2);
}

#[tokio::test]
async fn only_the_owner_moderates() {
    let site = Site::open();
    let id = site.accepted(2).await;

    assert!(matches!(
        site.read
            .handle(ListComments {
                actor: reader(2),
                language: Language::English
            })
            .await,
        Err(DiscussionError::Denied(_))
    ));
    let remove = |actor| {
        site.write.handle(RemoveComment {
            actor,
            id: id.clone(),
        })
    };
    assert!(matches!(
        remove(reader(2)).await,
        Err(DiscussionError::Denied(_))
    ));
    remove(owner()).await.expect("removed");
    assert_eq!(site.listed().await, []);
    assert_eq!(site.read_by(Actor::Visitor).await.threads, []);
}

#[tokio::test]
async fn the_comments_go_with_what_they_are_about() {
    let site = Site::open();
    site.accepted(2).await;
    let tidy = || {
        site.write
            .inner()
            .handle(TidyDiscussions { now: Utc::now() })
    };

    tidy().await.expect("tidied");
    assert_eq!(site.listed().await.len(), 1);

    site.host.articles.lock().expect("a lock").clear();
    tidy().await.expect("tidied");
    assert_eq!(site.listed().await, []);
}
