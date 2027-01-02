//! What the people of a project are told by email, and when.
//!
//! Nothing is queued: what to tell is read from what happened since someone
//! was last told. An event kept can then never miss its email, and what was
//! read meanwhile needs none.

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use crate::{Author, EventKind, Message, Phase, Project};

/// What someone may choose to be told of, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NewsTopic {
    Messages,
    /// The project itself: deliverables to approve, phases closed, stops.
    Phases,
    Documents,
}

impl NewsTopic {
    pub const ALL: [Self; 3] = [Self::Messages, Self::Phases, Self::Documents];

    pub fn code(self) -> &'static str {
        match self {
            Self::Messages => "messages",
            Self::Phases => "phases",
            Self::Documents => "documents",
        }
    }

    pub fn named(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|topic| topic.code() == code)
    }
}

/// What happened on a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    Said(String),
    /// A document was handed over; its first version is 1.
    Deposited {
        name: String,
        version: usize,
    },
    Opened,
    Submitted(Phase),
    ChangesAsked(Phase),
    Approved(Phase),
    Stopped,
    Resumed,
    Reviewed,
    /// A member said what they think of the collaboration.
    GaveFeedback,
    /// The owner would like to tell the project as a case study.
    StoryAsked,
    StoryAgreed,
    StoryDeclined,
}

/// Something that happened on a project, worth telling its people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    pub at: DateTime<Utc>,
    pub by: Author,
    pub what: What,
}

impl News {
    pub fn topic(&self) -> NewsTopic {
        match self.what {
            What::Said(_) => NewsTopic::Messages,
            What::Deposited { .. } => NewsTopic::Documents,
            _ => NewsTopic::Phases,
        }
    }
}

impl From<&Message> for News {
    fn from(message: &Message) -> Self {
        Self {
            at: message.at(),
            by: message.by().clone(),
            what: What::Said(message.text().to_owned()),
        }
    }
}

impl Project {
    /// What of its history is worth an email, the oldest first. A phase that
    /// begins is not: it follows an approval, which is.
    pub fn news(&self) -> Vec<News> {
        let mut under_way = Phase::Needs;
        let mut news = Vec::new();

        for event in self.history() {
            let what = match &event.kind {
                EventKind::Started(phase) => {
                    under_way = *phase;
                    continue;
                }
                EventKind::Renamed(_) => continue,
                EventKind::Opened => What::Opened,
                EventKind::Submitted(_) => What::Submitted(under_way),
                EventKind::ChangesAsked(_) => What::ChangesAsked(under_way),
                EventKind::Approved => What::Approved(under_way),
                EventKind::Stopped(_) => What::Stopped,
                EventKind::Resumed => What::Resumed,
                EventKind::Reviewed(_) => What::Reviewed,
            };

            news.push(News {
                at: event.at,
                by: event.by.clone(),
                what,
            });
        }

        news
    }
}

/// Someone who follows a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    Owner(Uuid),
    Client(Uuid),
}

impl Reader {
    pub fn account(self) -> Uuid {
        match self {
            Self::Owner(account) | Self::Client(account) => account,
        }
    }

    /// Whether `author` is this very person.
    pub fn is(self, author: &Author) -> bool {
        match (self, author) {
            (Self::Owner(_), Author::Owner) => true,
            (Self::Client(reader), Author::Client { account, .. }) => reader == *account,
            _ => false,
        }
    }
}

/// How far someone has followed a project, and what they want to hear of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Following {
    pub reader: Reader,
    /// What happened up to then was told, or needed not be.
    pub told_until: DateTime<Utc>,
    /// The thread was read up to then.
    pub read_until: Option<DateTime<Utc>>,
    pub wanted: Vec<NewsTopic>,
}

/// What an email tells, and up to when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digest {
    pub until: DateTime<Utc>,
    /// The oldest first; empty when nothing of it concerns them.
    pub news: Vec<News>,
}

impl Following {
    /// An email waits until nothing more happened for that long, so that
    /// messages sent one after the other make one email.
    pub const QUIET: TimeDelta = TimeDelta::minutes(5);
    /// A conversation that goes on is told after that long all the same.
    pub const LONGEST_WAIT: TimeDelta = TimeDelta::minutes(30);
    /// What is older than that is no news: nobody is told of it any more.
    pub const STALE: TimeDelta = TimeDelta::days(1);

    /// What to tell now of `happened`, the oldest first; `None` when there
    /// is nothing new, or when it is worth waiting.
    pub fn digest(&self, happened: &[News], now: DateTime<Utc>) -> Option<Digest> {
        let new: Vec<_> = happened
            .iter()
            .filter(|news| news.at > self.told_until)
            .collect();
        let until = new.last()?.at;
        let news: Vec<_> = new
            .into_iter()
            .filter(|news| self.concerns(news))
            .cloned()
            .collect();

        if let (Some(first), Some(last)) = (news.first(), news.last()) {
            let still = now - last.at < Self::QUIET && now - first.at < Self::LONGEST_WAIT;

            if still {
                return None;
            }
        }

        Some(Digest { until, news })
    }

    fn concerns(&self, news: &News) -> bool {
        let read = news.topic() == NewsTopic::Messages
            && self.read_until.is_some_and(|until| news.at <= until);
        !read && !self.reader.is(&news.by) && self.wanted.contains(&news.topic())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grace() -> Author {
        Author::Client {
            account: Uuid::from_u128(1),
            name: "Grace Hopper".to_owned(),
        }
    }

    fn said(by: Author, at: DateTime<Utc>) -> News {
        News {
            at,
            by,
            what: What::Said("Hello".to_owned()),
        }
    }

    fn owner(told_until: DateTime<Utc>) -> Following {
        Following {
            reader: Reader::Owner(Uuid::from_u128(9)),
            told_until,
            read_until: None,
            wanted: NewsTopic::ALL.to_vec(),
        }
    }

    #[test]
    fn messages_sent_one_after_the_other_make_one_email() {
        let start = Utc::now();
        let minute = TimeDelta::minutes(1);
        let happened: Vec<_> = (1..=3).map(|n| said(grace(), start + minute * n)).collect();
        let owner = owner(start);

        assert_eq!(owner.digest(&happened, start + minute * 4), None);
        let told = owner
            .digest(&happened, start + minute * 8)
            .expect("an email");
        assert_eq!(told.news.len(), 3);

        let after = Following {
            told_until: told.until,
            ..owner
        };
        assert_eq!(after.digest(&happened, start + minute * 9), None);
    }

    #[test]
    fn a_conversation_that_goes_on_is_told_all_the_same() {
        let start = Utc::now();
        let happened: Vec<_> = (1..=31)
            .map(|n| said(grace(), start + TimeDelta::minutes(n)))
            .collect();
        let now = start + TimeDelta::minutes(31);

        assert_eq!(
            owner(start)
                .digest(&happened, now)
                .map(|told| told.news.len()),
            Some(31)
        );
    }

    #[test]
    fn nobody_is_told_of_what_they_did_read_or_refused() {
        let start = Utc::now();
        let at = start + TimeDelta::minutes(1);
        let later = start + TimeDelta::hours(1);
        let happened = [said(grace(), at)];
        let nothing = Some(Digest {
            until: at,
            news: Vec::new(),
        });
        let own = Following {
            reader: Reader::Client(Uuid::from_u128(1)),
            ..owner(start)
        };
        let read = Following {
            read_until: Some(at),
            ..owner(start)
        };
        let refused = Following {
            wanted: vec![NewsTopic::Phases],
            ..owner(start)
        };

        for following in [own, read, refused] {
            assert_eq!(following.digest(&happened, later), nothing);
        }

        let colleague = Following {
            reader: Reader::Client(Uuid::from_u128(2)),
            ..owner(start)
        };
        assert_eq!(
            colleague
                .digest(&happened, later)
                .map(|told| told.news.len()),
            Some(1)
        );
    }
}
