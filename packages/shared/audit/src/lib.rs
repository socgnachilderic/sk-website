//! The journal of the owner's changes.
//!
//! [`sk_kernel::Recorded`] writes it; [`PgAuditTrail`] keeps it in
//! PostgreSQL (`audit_entries`) and [`JournalHandler`] reads it, for the
//! owner only.

mod postgres;
mod records;

use std::sync::Arc;

use sk_kernel::{
    AccessDenied, Actor, AuditTrail, Grant, JournalPage, JournalQuery, QueryHandler,
    RepositoryError,
};

pub use postgres::PgAuditTrail;
pub use records::PgJournalRecords;

/// Reads a page of the journal.
#[derive(Debug, Clone)]
pub struct ReadJournal {
    pub actor: Actor,
    pub query: JournalQuery,
}

#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error(transparent)]
    Denied(#[from] AccessDenied),
    #[error(transparent)]
    Storage(#[from] RepositoryError),
}

/// Hands the journal to the owner, and to nobody else.
#[derive(Debug)]
pub struct JournalHandler<T> {
    trail: Arc<T>,
}

impl<T> JournalHandler<T> {
    pub fn new(trail: Arc<T>) -> Self {
        Self { trail }
    }
}

impl<T: AuditTrail> QueryHandler<ReadJournal> for JournalHandler<T> {
    type Output = JournalPage;
    type Error = JournalError;

    async fn handle(&self, query: ReadJournal) -> Result<JournalPage, JournalError> {
        query.actor.require(Grant::Owner)?;
        Ok(self.trail.entries(query.query).await?)
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::MemoryTrail;

    use super::*;

    #[tokio::test]
    async fn only_the_owner_reads_the_journal() {
        let journal = JournalHandler::new(Arc::new(MemoryTrail::default()));
        let read = |actor| ReadJournal {
            actor,
            query: JournalQuery::default(),
        };
        let recruiter = Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Recruiter],
        };
        let owner = Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        };

        assert!(journal.handle(read(Actor::Visitor)).await.is_err());
        assert!(journal.handle(read(recruiter)).await.is_err());
        assert!(journal.handle(read(owner)).await.is_ok());
    }
}
