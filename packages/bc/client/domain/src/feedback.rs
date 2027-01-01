use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use sk_kernel::Language;
use uuid::Uuid;

use crate::error::words;
use crate::{ProjectId, ValidationError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FeedbackId(Uuid);

impl FeedbackId {
    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for FeedbackId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for FeedbackId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}

/// The agreement of its author to a feedback being published, as worded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agreement {
    pub at: DateTime<Utc>,
    /// The organisation they let appear beside their name.
    pub organisation: Option<String>,
}

/// Who among the client's people gives a feedback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackAuthor {
    pub account: Uuid,
    pub name: String,
}

/// What a client says about the collaboration.
///
/// The owner may publish it as a testimonial, only while its author agrees
/// to it: the agreement is about these very words, so other words need
/// another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feedback {
    id: FeedbackId,
    project: ProjectId,
    by: FeedbackAuthor,
    text: String,
    language: Language,
    written_at: DateTime<Utc>,
    agreement: Option<Agreement>,
    published_at: Option<DateTime<Utc>>,
}

/// A [`Feedback`] as stored.
#[derive(Debug, Clone)]
pub struct FeedbackRecord {
    pub id: FeedbackId,
    pub project: ProjectId,
    pub by: FeedbackAuthor,
    pub text: String,
    pub language: Language,
    pub written_at: DateTime<Utc>,
    pub agreement: Option<Agreement>,
    pub published_at: Option<DateTime<Utc>>,
}

impl Feedback {
    pub const LONGEST: usize = 2000;

    /// # Errors
    ///
    /// [`ValidationError`] when the text is blank or too long.
    pub fn give(
        project: ProjectId,
        by: FeedbackAuthor,
        text: &str,
        language: Language,
        agreement: Option<Agreement>,
        now: DateTime<Utc>,
    ) -> Result<Self, ValidationError> {
        Self::restore(FeedbackRecord {
            id: FeedbackId(Uuid::new_v4()),
            project,
            by,
            text: text.to_owned(),
            language,
            written_at: now,
            agreement,
            published_at: None,
        })
    }

    /// # Errors
    ///
    /// [`ValidationError`] when what is stored breaks a rule.
    pub fn restore(record: FeedbackRecord) -> Result<Self, ValidationError> {
        if record.published_at.is_some() && record.agreement.is_none() {
            return Err(ValidationError::NotAgreed);
        }

        Ok(Self {
            id: record.id,
            project: record.project,
            by: record.by,
            text: words("feedback", &record.text, Self::LONGEST)?,
            language: record.language,
            written_at: record.written_at,
            agreement: record.agreement,
            published_at: record.published_at,
        })
    }

    /// Its author says it otherwise, or changes their mind about it being
    /// published. It leaves the site unless the words and what appears
    /// beside them are those the owner published.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when the text is blank or too long.
    pub fn reword(
        &mut self,
        text: &str,
        language: Language,
        agreement: Option<Agreement>,
        now: DateTime<Utc>,
    ) -> Result<(), ValidationError> {
        let text = words("feedback", text, Self::LONGEST)?;
        let shown = |agreement: &Option<Agreement>| {
            agreement
                .as_ref()
                .map(|agreement| agreement.organisation.clone())
        };
        let same_words = text == self.text && language == self.language;
        let same_agreement = shown(&agreement) == shown(&self.agreement);

        if same_words && same_agreement {
            return Ok(());
        }

        if !same_words {
            self.written_at = now;
        }

        self.text = text;
        self.language = language;
        self.agreement = agreement;
        self.published_at = None;
        Ok(())
    }

    /// The owner shows it on the site, or takes it off.
    ///
    /// # Errors
    ///
    /// [`ValidationError::NotAgreed`] without its author's agreement.
    pub fn show(&mut self, shown: bool, now: DateTime<Utc>) -> Result<(), ValidationError> {
        if shown && self.agreement.is_none() {
            return Err(ValidationError::NotAgreed);
        }

        self.published_at = shown.then(|| self.published_at.unwrap_or(now));
        Ok(())
    }

    pub fn id(&self) -> FeedbackId {
        self.id
    }

    pub fn project(&self) -> ProjectId {
        self.project
    }

    pub fn by(&self) -> &FeedbackAuthor {
        &self.by
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn written_at(&self) -> DateTime<Utc> {
        self.written_at
    }

    pub fn agreement(&self) -> Option<&Agreement> {
        self.agreement.as_ref()
    }

    pub fn published_at(&self) -> Option<DateTime<Utc>> {
        self.published_at
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    const AGREED: Option<Agreement> = Some(Agreement {
        at: DateTime::UNIX_EPOCH,
        organisation: None,
    });

    fn feedback(agreement: Option<Agreement>) -> Feedback {
        Feedback::give(
            ProjectId::generate(),
            FeedbackAuthor {
                account: Uuid::nil(),
                name: "Grace Hopper".to_owned(),
            },
            "Clear from end to end.",
            Language::English,
            agreement,
            DateTime::UNIX_EPOCH,
        )
        .expect("a feedback")
    }

    #[test]
    fn nothing_is_published_without_its_author_s_agreement() {
        let now = Utc::now();
        let mut kept = feedback(None);
        assert_eq!(kept.show(true, now), Err(ValidationError::NotAgreed));
        assert_eq!(kept.published_at(), None);

        let mut agreed = feedback(AGREED);
        agreed.show(true, now).expect("published");
        assert_eq!(agreed.published_at(), Some(now));
    }

    #[test]
    fn other_words_need_another_agreement_and_another_publication() {
        let now = DateTime::UNIX_EPOCH + TimeDelta::days(1);
        let mut feedback = feedback(AGREED);
        feedback.show(true, now).expect("published");

        feedback
            .reword("Clear from end to end.", Language::English, AGREED, now)
            .expect("unchanged");
        assert_eq!(feedback.published_at(), Some(now), "nothing changed");

        feedback
            .reword("Clear, and on time.", Language::English, AGREED, now)
            .expect("reworded");
        assert_eq!(feedback.published_at(), None);
        assert_eq!(feedback.written_at(), now);
    }

    #[test]
    fn an_agreement_taken_back_takes_the_testimonial_off() {
        let now = Utc::now();
        let mut feedback = feedback(AGREED);
        feedback.show(true, now).expect("published");

        feedback
            .reword("Clear from end to end.", Language::English, None, now)
            .expect("taken back");

        assert_eq!(feedback.published_at(), None);
        assert_eq!(feedback.show(true, now), Err(ValidationError::NotAgreed));
        assert_eq!(feedback.written_at(), DateTime::UNIX_EPOCH);
    }
}
