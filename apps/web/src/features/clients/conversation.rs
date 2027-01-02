use serde::{Deserialize, Serialize};

use crate::shared::i18n::Moment;

/// A message of a project's thread, as one of its people reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct MessageView {
    pub(crate) id: String,
    pub(crate) at: Moment,
    /// The client's name; `None` for the owner.
    pub(crate) client: Option<String>,
    /// Whether the reader wrote it.
    pub(crate) mine: bool,
    pub(crate) text: String,
}

/// A page of a project's thread.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ThreadView {
    /// The oldest first.
    pub(crate) messages: Vec<MessageView>,
    /// Whether there are older ones.
    pub(crate) more: bool,
    /// Up to when the reader had read it.
    pub(crate) read_until: Option<Moment>,
}

impl ThreadView {
    /// Takes the messages of `page` not held yet, each in its place.
    pub(crate) fn take(&mut self, page: Vec<MessageView>) {
        for message in page {
            if self.messages.iter().all(|held| held.id != message.id) {
                self.messages.push(message);
            }
        }

        self.messages.sort_by_key(|message| message.at.0);
    }

    /// The first message of someone else the reader had not read.
    pub(crate) fn first_new(&self) -> Option<&MessageView> {
        let read = self.read_until.map_or(i64::MIN, |until| until.0);
        self.messages
            .iter()
            .find(|message| !message.mine && message.at.0 > read)
    }
}

/// What someone may choose to be told of by email.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum NewsTopic {
    Messages,
    Phases,
    Documents,
}

impl NewsTopic {
    pub(crate) const ALL: [Self; 3] = [Self::Messages, Self::Phases, Self::Documents];
}

#[cfg(feature = "ssr")]
mod from_the_context {
    use client_application::{MessageDto, ThreadDto};

    use super::{MessageView, NewsTopic, ThreadView};

    impl From<MessageDto> for MessageView {
        fn from(message: MessageDto) -> Self {
            Self {
                id: message.id,
                at: message.at.into(),
                client: message.client,
                mine: message.mine,
                text: message.text,
            }
        }
    }

    impl From<ThreadDto> for ThreadView {
        fn from(thread: ThreadDto) -> Self {
            Self {
                messages: thread.messages.into_iter().map(Into::into).collect(),
                more: thread.more,
                read_until: thread.read_until.map(Into::into),
            }
        }
    }

    impl From<client_domain::NewsTopic> for NewsTopic {
        fn from(topic: client_domain::NewsTopic) -> Self {
            match topic {
                client_domain::NewsTopic::Messages => Self::Messages,
                client_domain::NewsTopic::Phases => Self::Phases,
                client_domain::NewsTopic::Documents => Self::Documents,
            }
        }
    }

    impl From<NewsTopic> for client_domain::NewsTopic {
        fn from(topic: NewsTopic) -> Self {
            match topic {
                NewsTopic::Messages => Self::Messages,
                NewsTopic::Phases => Self::Phases,
                NewsTopic::Documents => Self::Documents,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, at: i64, mine: bool) -> MessageView {
        MessageView {
            id: id.to_owned(),
            at: Moment(at),
            client: None,
            mine,
            text: "Hello".to_owned(),
        }
    }

    #[test]
    fn a_page_read_again_brings_only_what_is_new() {
        let mut thread = ThreadView {
            messages: vec![message("b", 2, true), message("c", 3, false)],
            more: true,
            read_until: Some(Moment(1)),
        };
        thread.take(vec![
            message("c", 3, false),
            message("d", 4, false),
            message("a", 1, false),
        ]);
        let ids: Vec<_> = thread
            .messages
            .iter()
            .map(|held| held.id.as_str())
            .collect();
        assert_eq!(ids, ["a", "b", "c", "d"]);
        assert_eq!(thread.first_new().map(|new| new.id.as_str()), Some("c"));
    }
}
