//! The journal of changes: who changed what, and when.
//!
//! A command that changes the owner's content says what it does by
//! implementing [`Audited`]; [`Recorded`] wraps the handler of such commands
//! and writes a line in the [`AuditTrail`] each time one succeeds. The
//! handler itself knows nothing of the journal, and a command cannot pass
//! through a recorded handler without saying what it does.

use std::future::Future;
use std::sync::Arc;

use chrono::{DateTime, Utc};

use crate::{Actor, CommandHandler, Page, PageRequest, RepositoryError};

/// What a change was made to: a kind of thing (`article`, `topic`…) and its
/// identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    pub kind: &'static str,
    pub id: String,
}

impl Subject {
    pub fn new<T: ToString + ?Sized>(kind: &'static str, id: &T) -> Self {
        Self {
            kind,
            id: id.to_string(),
        }
    }
}

/// A change told for the journal: who made it, what it did (`trashed`,
/// `published`…), to what, and the name it bore then, which the journal
/// keeps once the thing is gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditNote {
    /// The account acting; none for the site itself (the trash emptied on
    /// time).
    pub actor: Option<uuid::Uuid>,
    pub action: &'static str,
    pub subject: Subject,
    pub label: String,
}

impl AuditNote {
    pub fn new(actor: &Actor, action: &'static str, subject: Subject) -> Self {
        Self {
            actor: actor.signed_in().ok(),
            action,
            subject,
            label: String::new(),
        }
    }

    /// The same note, naming its subject.
    #[must_use]
    pub fn labelled(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

/// A command whose success the journal records.
pub trait Audited<O> {
    /// What the command is about to do, read before it runs.
    fn audit(&self) -> AuditNote;

    /// Completes the note with what only the outcome tells (the title of what
    /// was removed). Nothing by default.
    fn complete(note: &mut AuditNote, output: &O) {
        let _ = (note, output);
    }

    /// Whether the outcome changed nothing worth a line (an empty trash
    /// emptied). Never, by default.
    fn changed_nothing(output: &O) -> bool {
        let _ = output;
        false
    }
}

/// A line of the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEntry {
    pub note: AuditNote,
    pub occurred: DateTime<Utc>,
}

/// Which lines of the journal to read: all of them or those about one kind
/// of thing, those whose name holds a text, a page at a time, the latest
/// first.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JournalQuery {
    pub kind: Option<String>,
    pub text: String,
    pub page: PageRequest,
}

/// A line of the journal as read back: names as they were stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalLine {
    pub actor: Option<uuid::Uuid>,
    pub action: String,
    pub kind: String,
    pub id: String,
    pub label: String,
    pub occurred: DateTime<Utc>,
}

impl From<AuditEntry> for JournalLine {
    fn from(entry: AuditEntry) -> Self {
        let AuditEntry { note, occurred } = entry;
        Self {
            actor: note.actor,
            action: note.action.to_owned(),
            kind: note.subject.kind.to_owned(),
            id: note.subject.id,
            label: note.label,
            occurred,
        }
    }
}

/// A page of the journal, and how many lines each kind of thing has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalPage {
    pub entries: Page<JournalLine>,
    pub kinds: Vec<(String, u64)>,
}

/// Persistence port of the journal.
pub trait AuditTrail: Send + Sync {
    /// Keeps `entry`. The same change repeated by the same actor on the same
    /// thing within [`GATHERING_MINUTES`] (a draft saved as it
    /// is typed) moves the previous line to the latest moment instead of
    /// adding one.
    fn record(&self, entry: AuditEntry)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;

    fn entries(
        &self,
        query: JournalQuery,
    ) -> impl Future<Output = Result<JournalPage, RepositoryError>> + Send;
}

/// How long repeats of one change are gathered into one line.
pub const GATHERING_MINUTES: i64 = 30;

/// A command handler whose successes are written in the journal.
#[derive(Debug)]
pub struct Recorded<H, T> {
    inner: H,
    trail: Arc<T>,
}

impl<H, T> Recorded<H, T> {
    pub fn new(inner: H, trail: Arc<T>) -> Self {
        Self { inner, trail }
    }

    /// The handler recorded, for what it offers besides commands.
    pub fn inner(&self) -> &H {
        &self.inner
    }
}

impl<C, H, T> CommandHandler<C> for Recorded<H, T>
where
    C: Audited<H::Output> + Send,
    H: CommandHandler<C>,
    H::Output: Send,
    T: AuditTrail,
{
    type Output = H::Output;
    type Error = H::Error;

    async fn handle(&self, command: C) -> Result<Self::Output, Self::Error> {
        let mut note = command.audit();
        let output = self.inner.handle(command).await?;

        if C::changed_nothing(&output) {
            return Ok(output);
        }

        C::complete(&mut note, &output);
        let action = note.action;
        let entry = AuditEntry {
            note,
            occurred: Utc::now(),
        };

        // The change is made: a journal that cannot be written must not
        // undo it, so the failure is told to the logs instead.
        if let Err(error) = self.trail.record(entry).await {
            tracing::error!(%error, action, "the journal could not record a change");
        }

        Ok(output)
    }
}

/// A journal kept in memory: what use case tests read back.
#[derive(Debug, Default)]
pub struct MemoryTrail(std::sync::Mutex<Vec<AuditEntry>>);

impl MemoryTrail {
    /// The lines written, in their order.
    pub fn notes(&self) -> Vec<AuditNote> {
        self.lines()
            .iter()
            .map(|entry| entry.note.clone())
            .collect()
    }

    fn lines(&self) -> std::sync::MutexGuard<'_, Vec<AuditEntry>> {
        // A poisoned lock only means another test thread panicked.
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl AuditTrail for MemoryTrail {
    fn record(
        &self,
        entry: AuditEntry,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send {
        self.lines().push(entry);
        std::future::ready(Ok(()))
    }

    fn entries(
        &self,
        query: JournalQuery,
    ) -> impl Future<Output = Result<JournalPage, RepositoryError>> + Send {
        let lines: Vec<JournalLine> = self
            .lines()
            .iter()
            .cloned()
            .map(JournalLine::from)
            .collect();
        let total = u64::try_from(lines.len()).unwrap_or(u64::MAX);
        std::future::ready(Ok(JournalPage {
            entries: Page::new(lines, total, query.page),
            kinds: Vec::new(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Grant;

    struct Remove {
        actor: Actor,
        id: u32,
        fails: bool,
    }

    impl Audited<String> for Remove {
        fn audit(&self) -> AuditNote {
            AuditNote::new(&self.actor, "trashed", Subject::new("article", &self.id))
        }

        fn complete(note: &mut AuditNote, title: &String) {
            note.label.clone_from(title);
        }
    }

    #[derive(Debug, thiserror::Error)]
    #[error("refused")]
    struct Refused;

    struct Shelf;

    impl CommandHandler<Remove> for Shelf {
        type Output = String;
        type Error = Refused;

        fn handle(&self, command: Remove) -> impl Future<Output = Result<String, Refused>> + Send {
            std::future::ready(if command.fails {
                Err(Refused)
            } else {
                Ok(format!("Article {}", command.id))
            })
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = std::pin::pin!(future);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());

        loop {
            if let std::task::Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
        }
    }

    #[test]
    fn a_success_is_written_with_what_it_changed_and_who_did_it() {
        let trail = Arc::new(MemoryTrail::default());
        let shelf = Recorded::new(Shelf, trail.clone());
        let owner = uuid::Uuid::new_v4();
        let actor = Actor::Account {
            id: owner,
            grants: vec![Grant::Owner],
        };

        let title = block_on(shelf.handle(Remove {
            actor: actor.clone(),
            id: 7,
            fails: false,
        }))
        .expect("done");
        let refused = block_on(shelf.handle(Remove {
            actor,
            id: 8,
            fails: true,
        }));

        assert_eq!(title, "Article 7");
        assert!(refused.is_err());
        let notes = trail.notes();
        assert_eq!(notes.len(), 1, "a failure changes nothing to record");
        assert_eq!(notes[0].actor, Some(owner));
        assert_eq!(notes[0].subject, Subject::new("article", &7));
        assert_eq!(notes[0].label, "Article 7");
    }
}
