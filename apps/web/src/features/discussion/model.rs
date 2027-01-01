use serde::{Deserialize, Serialize};

use crate::features::document::BlockView;
use crate::i18n::Locale;
use crate::shared::i18n::Moment;

/// A comment as its reader gets it.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a plain fact about the comment, any mix of them may hold"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CommentView {
    pub(crate) id: String,
    /// `None` once its author left the site.
    pub(crate) author: Option<String>,
    pub(crate) by_owner: bool,
    pub(crate) mine: bool,
    /// `None` where a comment stood: its answers keep its place.
    pub(crate) body: Option<Body>,
    pub(crate) at: Moment,
    pub(crate) edited: bool,
    pub(crate) waiting: bool,
    /// What its author typed, and until when they may correct it.
    pub(crate) correction: Option<(String, Moment)>,
}

/// What a comment says, and in which language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Body {
    pub(crate) language: Locale,
    pub(crate) blocks: Vec<BlockView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ThreadView {
    pub(crate) comment: CommentView,
    pub(crate) answers: Vec<CommentView>,
}

/// What the reader may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Standing {
    Visitor,
    /// Their first comment waits for the owner.
    Newcomer,
    Trusted,
    Blocked,
}

/// What is said about `target`, the oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct DiscussionView {
    pub(crate) target: String,
    pub(crate) standing: Standing,
    pub(crate) threads: Vec<ThreadView>,
}

impl DiscussionView {
    /// How many comments and answers are read.
    pub(crate) fn count(&self) -> usize {
        self.threads
            .iter()
            .map(|thread| usize::from(thread.comment.body.is_some()) + thread.answers.len())
            .sum()
    }

    /// Adds what the reader just wrote, under what it answers.
    pub(crate) fn add(&mut self, comment: CommentView, answers: Option<&str>) {
        let Some(answered) = answers else {
            self.threads.push(ThreadView {
                comment,
                answers: Vec::new(),
            });
            return;
        };

        if let Some(thread) = self
            .threads
            .iter_mut()
            .find(|thread| thread.comment.id == answered)
        {
            thread.answers.push(comment);
        }
    }

    /// Puts a corrected comment where it stood.
    pub(crate) fn replace(&mut self, comment: CommentView) {
        let held = self.threads.iter_mut().find_map(|thread| {
            std::iter::once(&mut thread.comment)
                .chain(&mut thread.answers)
                .find(|held| held.id == comment.id)
        });

        if let Some(held) = held {
            *held = comment;
        }
    }

    /// Takes a comment off, leaving its place when it was answered.
    pub(crate) fn take_off(&mut self, id: &str) {
        for thread in &mut self.threads {
            thread.answers.retain(|answer| answer.id != id);

            if thread.comment.id == id {
                thread.comment.body = None;
                thread.comment.author = None;
                thread.comment.mine = false;
                thread.comment.correction = None;
            }
        }

        self.threads
            .retain(|thread| thread.comment.body.is_some() || !thread.answers.is_empty());
    }
}

#[cfg(feature = "ssr")]
mod from_dto {
    use discussion_application::{CommentDto, DiscussionDto, Standing as StandingDto, ThreadDto};
    use discussion_domain::Target;
    use sk_document::ContentKind;

    use super::{Body, CommentView, DiscussionView, Standing, ThreadView};
    use crate::features::document::shown_blocks;

    impl From<CommentDto> for CommentView {
        fn from(dto: CommentDto) -> Self {
            Self {
                id: dto.id,
                author: dto.author,
                by_owner: dto.by_owner,
                mine: dto.mine,
                body: dto.body.map(|body| Body {
                    language: dto.language.into(),
                    // A comment holds neither images nor drawings.
                    blocks: shown_blocks(&body, ContentKind::Articles, |_| None),
                }),
                at: dto.written_at.into(),
                edited: dto.edited,
                waiting: dto.waiting,
                correction: dto.correction.map(|(source, until)| (source, until.into())),
            }
        }
    }

    impl From<ThreadDto> for ThreadView {
        fn from(dto: ThreadDto) -> Self {
            Self {
                comment: dto.comment.into(),
                answers: dto.answers.into_iter().map(Into::into).collect(),
            }
        }
    }

    impl DiscussionView {
        pub(crate) fn of(target: Target, dto: DiscussionDto) -> Self {
            Self {
                target: target.to_string(),
                standing: match dto.standing {
                    StandingDto::Visitor => Standing::Visitor,
                    StandingDto::Newcomer => Standing::Newcomer,
                    StandingDto::Trusted => Standing::Trusted,
                    StandingDto::Blocked => Standing::Blocked,
                },
                threads: dto.threads.into_iter().map(Into::into).collect(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comment(id: &str) -> CommentView {
        CommentView {
            id: id.to_owned(),
            author: Some("Grace".to_owned()),
            by_owner: false,
            mine: true,
            body: Some(Body {
                language: Locale::en,
                blocks: Vec::new(),
            }),
            at: Moment(0),
            edited: false,
            waiting: false,
            correction: None,
        }
    }

    #[test]
    fn a_comment_taken_off_leaves_its_place_to_its_answers() {
        let mut discussion = DiscussionView {
            target: String::new(),
            standing: Standing::Trusted,
            threads: Vec::new(),
        };
        discussion.add(comment("a"), None);
        discussion.add(comment("b"), None);
        discussion.add(comment("c"), Some("a"));
        assert_eq!(discussion.count(), 3);

        discussion.take_off("b");
        discussion.take_off("a");
        assert_eq!(discussion.threads.len(), 1);
        assert_eq!(discussion.count(), 1);

        discussion.take_off("c");
        assert_eq!(discussion.threads, []);
    }

    #[test]
    fn a_corrected_comment_stays_where_it_stood() {
        let mut discussion = DiscussionView {
            target: String::new(),
            standing: Standing::Trusted,
            threads: Vec::new(),
        };
        discussion.add(comment("a"), None);
        discussion.add(comment("b"), Some("a"));
        discussion.replace(CommentView {
            edited: true,
            ..comment("b")
        });

        assert!(discussion.threads[0].answers[0].edited);
        assert!(!discussion.threads[0].comment.edited);
    }
}
