use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, TimeDelta, Utc};
use sk_kernel::Language;
use uuid::Uuid;

use crate::{CommentText, Target, ValidationError};

/// Names a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommentId(Uuid);

impl CommentId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for CommentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for CommentId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// Who wrote a comment, and the name they appear under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    pub account: Uuid,
    pub name: String,
    pub is_owner: bool,
}

/// Whether a comment is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// A newcomer's, until the owner accepts it.
    Waiting,
    Published,
    /// Taken off the page by the owner, who may put it back.
    Hidden,
    /// Its text is erased. Only its place stays, for the answers it got.
    Removed,
}

impl State {
    pub const ALL: [Self; 4] = [Self::Waiting, Self::Published, Self::Hidden, Self::Removed];

    pub fn code(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Published => "published",
            Self::Hidden => "hidden",
            Self::Removed => "removed",
        }
    }
}

/// What the owner decides about a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    /// It is accepted, or put back.
    Publish,
    Hide,
    /// What was reported is fine as it is.
    Keep,
}

/// What a comment is made of, read back from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentRecord {
    pub id: CommentId,
    pub target: Target,
    pub answers: Option<CommentId>,
    pub author: Option<Author>,
    pub text: Option<CommentText>,
    pub language: Language,
    pub written_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub state: State,
}

/// A comment, or an answer to one: answers are never answered themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment(CommentRecord);

impl Comment {
    /// How long its author may correct it.
    pub const CORRECTED_WITHIN: TimeDelta = TimeDelta::minutes(15);

    pub fn write(
        target: Target,
        answers: Option<&Self>,
        author: Author,
        text: CommentText,
        language: Language,
        state: State,
        now: DateTime<Utc>,
    ) -> Self {
        Self(CommentRecord {
            id: CommentId::generate(),
            target,
            // An answer to an answer joins the same thread.
            answers: answers.map(|answered| answered.answers().unwrap_or(answered.id())),
            author: Some(author),
            text: Some(text),
            language,
            written_at: now,
            edited_at: None,
            state,
        })
    }

    pub fn restore(record: CommentRecord) -> Self {
        Self(record)
    }

    /// The last moment its author may correct it.
    pub fn corrected_until(&self) -> DateTime<Utc> {
        self.0.written_at + Self::CORRECTED_WITHIN
    }

    pub fn is_by(&self, account: Uuid) -> bool {
        self.0
            .author
            .as_ref()
            .is_some_and(|author| author.account == account)
    }

    /// # Errors
    ///
    /// [`ValidationError::TooLate`] once [`Comment::CORRECTED_WITHIN`] has
    /// passed, [`ValidationError::WrongState`] for one that is no longer
    /// read.
    pub fn correct(
        &mut self,
        text: CommentText,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        if !matches!(self.0.state, State::Waiting | State::Published) {
            return Err(ValidationError::WrongState);
        }

        if now > self.corrected_until() {
            return Err(ValidationError::TooLate);
        }

        if self.0.text.as_ref() != Some(&text) {
            self.0.text = Some(text);
            self.0.edited_at = Some(now);
        }

        Ok(())
    }

    /// # Errors
    ///
    /// [`ValidationError::WrongState`] for a removed one, whose text is gone.
    pub fn decide(&mut self, deed: Deed) -> Result<(), ValidationError> {
        self.0.state = match (self.0.state, deed) {
            (State::Removed, _) | (State::Waiting | State::Hidden, Deed::Keep) => {
                return Err(ValidationError::WrongState);
            }
            (state, Deed::Keep) => state,
            (_, Deed::Publish) => State::Published,
            (_, Deed::Hide) => State::Hidden,
        };
        Ok(())
    }

    /// Erases its text for good.
    pub fn remove(&mut self) {
        self.0.text = None;
        self.0.state = State::Removed;
    }

    pub fn id(&self) -> CommentId {
        self.0.id
    }

    pub fn target(&self) -> Target {
        self.0.target
    }

    /// The comment it answers, if it is an answer.
    pub fn answers(&self) -> Option<CommentId> {
        self.0.answers
    }

    /// `None` once its author left the site.
    pub fn author(&self) -> Option<&Author> {
        self.0.author.as_ref()
    }

    /// `None` once removed.
    pub fn text(&self) -> Option<&CommentText> {
        self.0.text.as_ref()
    }

    pub fn language(&self) -> Language {
        self.0.language
    }

    pub fn written_at(&self) -> DateTime<Utc> {
        self.0.written_at
    }

    pub fn edited_at(&self) -> Option<DateTime<Utc>> {
        self.0.edited_at
    }

    pub fn state(&self) -> State {
        self.0.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TargetKind;

    fn text(source: &str) -> CommentText {
        CommentText::new(source).expect("a text")
    }

    fn comment(answers: Option<&Comment>, now: DateTime<Utc>) -> Comment {
        Comment::write(
            Target {
                kind: TargetKind::Article,
                id: Uuid::nil(),
            },
            answers,
            Author {
                account: Uuid::nil(),
                name: "Grace Hopper".to_owned(),
                is_owner: false,
            },
            text("Hello"),
            Language::English,
            State::Published,
            now,
        )
    }

    #[test]
    fn a_comment_is_corrected_for_a_quarter_of_an_hour() {
        let now = Utc::now();
        let mut comment = comment(None, now);

        comment
            .correct(text("Hello"), now + TimeDelta::minutes(1))
            .expect("in time");
        assert_eq!(comment.edited_at(), None, "nothing changed");

        let last = now + TimeDelta::minutes(15);
        comment.correct(text("Hello all"), last).expect("in time");
        assert_eq!(comment.edited_at(), Some(last));

        assert_eq!(
            comment.correct(text("Bye"), last + TimeDelta::seconds(1)),
            Err(ValidationError::TooLate)
        );
    }

    #[test]
    fn answers_stay_one_level_deep() {
        let first = comment(None, Utc::now());
        let answer = comment(Some(&first), Utc::now());
        let next = comment(Some(&answer), Utc::now());

        assert_eq!(answer.answers(), Some(first.id()));
        assert_eq!(next.answers(), Some(first.id()));
    }

    #[test]
    fn a_removed_comment_never_comes_back() {
        let now = Utc::now();
        let mut comment = comment(None, now);
        comment.decide(Deed::Hide).expect("hidden");
        assert_eq!(
            comment.correct(text("Hi"), now),
            Err(ValidationError::WrongState)
        );
        comment.decide(Deed::Publish).expect("put back");
        comment.remove();

        assert_eq!(comment.text(), None);
        assert_eq!(
            comment.decide(Deed::Publish),
            Err(ValidationError::WrongState)
        );
    }
}
