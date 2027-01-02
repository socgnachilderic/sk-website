use chrono::{DateTime, Utc};

use crate::error::line;
use crate::{Author, ProjectId, ValidationError};

/// The words a client wants kept out of a case study: names, figures.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptPrivate(Vec<String>);

impl KeptPrivate {
    pub const MOST: usize = 30;
    pub const LONGEST: usize = 100;
    /// A shorter word would hide parts of any text.
    pub const SHORTEST: usize = 2;

    /// One per line; blank lines and repeats are left out.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] when one is too short or too long, or when there
    /// are too many.
    pub fn new(lines: impl IntoIterator<Item = String>) -> Result<Self, ValidationError> {
        let mut kept: Vec<String> = Vec::new();

        for words in lines {
            if words.trim().is_empty() {
                continue;
            }

            let words = line("words kept private", &words, Self::LONGEST)?;

            if words.chars().count() < Self::SHORTEST {
                return Err(ValidationError::PrivateWordsTooShort {
                    least: Self::SHORTEST,
                });
            }

            if !kept.contains(&words) {
                kept.push(words);
            }
        }

        if kept.len() > Self::MOST {
            return Err(ValidationError::TooManyPrivateWords { most: Self::MOST });
        }

        Ok(Self(kept))
    }

    pub fn words(&self) -> &[String] {
        &self.0
    }
}

/// What the client decided about their project being told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoryDecision {
    Agreed(KeptPrivate),
    Declined,
}

/// The client's answer, kept with who gave it and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryAnswer {
    pub by: Author,
    pub at: DateTime<Utc>,
    pub decision: StoryDecision,
}

/// Whether a project may be told as a case study: the owner asks, the client
/// answers, and may change their mind at any time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryAgreement {
    project: ProjectId,
    asked_at: DateTime<Utc>,
    answer: Option<StoryAnswer>,
}

impl StoryAgreement {
    pub fn ask(project: ProjectId, now: DateTime<Utc>) -> Self {
        Self::restore(project, now, None)
    }

    pub fn restore(
        project: ProjectId,
        asked_at: DateTime<Utc>,
        answer: Option<StoryAnswer>,
    ) -> Self {
        Self {
            project,
            asked_at,
            answer,
        }
    }

    pub fn answer(&mut self, answer: StoryAnswer) {
        self.answer = Some(answer);
    }

    pub fn project(&self) -> ProjectId {
        self.project
    }

    pub fn asked_at(&self) -> DateTime<Utc> {
        self.asked_at
    }

    pub fn answered(&self) -> Option<&StoryAnswer> {
        self.answer.as_ref()
    }

    /// The words to keep out of the case study, while the client agrees to
    /// there being one.
    pub fn standing(&self) -> Option<&KeptPrivate> {
        match &self.answer.as_ref()?.decision {
            StoryDecision::Agreed(kept) => Some(kept),
            StoryDecision::Declined => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(lines: &[&str]) -> Result<KeptPrivate, ValidationError> {
        KeptPrivate::new(lines.iter().map(|line| (*line).to_owned()))
    }

    #[test]
    fn words_kept_private_are_read_one_per_line() {
        let kept = lines(&["  Acme   Corp ", "", "Acme Corp", "40 %"]).expect("words");
        assert_eq!(kept.words(), ["Acme Corp", "40 %"]);

        assert!(lines(&["a"]).is_err(), "it would hide any text");
        assert!(KeptPrivate::new((0..31).map(|n| format!("name {n}"))).is_err());
    }

    #[test]
    fn a_story_stands_only_while_the_client_agrees() {
        let now = Utc::now();
        let mut story = StoryAgreement::ask(ProjectId::generate(), now);
        assert_eq!(story.standing(), None);

        let answer = |decision| StoryAnswer {
            by: Author::erased(),
            at: now,
            decision,
        };
        story.answer(answer(StoryDecision::Agreed(KeptPrivate::default())));
        assert!(story.standing().is_some());

        story.answer(answer(StoryDecision::Declined));
        assert_eq!(story.standing(), None);
    }
}
