//! The recruiters the owner has invited, and their companies, kept in the
//! search index so the invitation form can suggest them: an invitation
//! files its recruiter and company, a rebuild files them all again from
//! the invitations. Only the owner finds them: the documents are private.

mod documents;
mod rebuild;
mod records;
mod suggest;

pub use documents::{COMPANIES, RECRUITERS};
pub use rebuild::{FileRecruiter, RebuildDirectory, Rebuilt};
pub use records::DirectoryRecords;
pub use suggest::{RecruiterSuggestion, SuggestCompanies, SuggestRecruiters};

use std::sync::Arc;

/// The directory's commands, over the accounts, the invitations and the
/// search index.
#[derive(Debug)]
pub struct DirectoryCommandHandler<A, I, S> {
    accounts: Arc<A>,
    invitations: Arc<I>,
    index: Arc<S>,
}

impl<A, I, S> DirectoryCommandHandler<A, I, S> {
    pub fn new(accounts: Arc<A>, invitations: Arc<I>, index: Arc<S>) -> Self {
        Self {
            accounts,
            invitations,
            index,
        }
    }
}

/// The directory's queries: the suggestions.
#[derive(Debug)]
pub struct DirectoryQueryHandler<A, I, S> {
    accounts: Arc<A>,
    invitations: Arc<I>,
    index: Arc<S>,
}

impl<A, I, S> DirectoryQueryHandler<A, I, S> {
    pub fn new(accounts: Arc<A>, invitations: Arc<I>, index: Arc<S>) -> Self {
        Self {
            accounts,
            invitations,
            index,
        }
    }
}

#[cfg(test)]
mod tests;
