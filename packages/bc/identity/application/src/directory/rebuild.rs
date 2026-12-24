use std::collections::HashSet;

use identity_domain::value_objects::AccountId;
use identity_domain::{AccountRepository, InvitationRepository};
use sk_kernel::{CommandHandler, SearchIndex};
use uuid::Uuid;

use super::documents::documents;
use super::{COMPANIES, DirectoryCommandHandler, RECRUITERS};
use crate::IdentityError;

/// Files a recruiter just invited, with the company of the invitation.
/// Called by the presentation layer once the invitation is sent: the
/// directory follows the invitations, it never holds one back.
#[derive(Debug, Clone)]
pub struct FileRecruiter {
    pub account: Uuid,
    pub company: Option<String>,
}

impl<A, I, S> CommandHandler<FileRecruiter> for DirectoryCommandHandler<A, I, S>
where
    A: AccountRepository,
    I: InvitationRepository,
    S: SearchIndex,
{
    type Output = ();
    type Error = IdentityError;

    async fn handle(&self, command: FileRecruiter) -> Result<(), IdentityError> {
        let Some(recruiter) = self
            .accounts
            .find(AccountId::from_uuid(command.account))
            .await?
        else {
            return Ok(());
        };

        self.index
            .upsert(documents(&recruiter, command.company.as_deref()))
            .await?;
        Ok(())
    }
}

/// Empties the directory and files again every recruiter ever invited,
/// each with the company of their latest invitation. For the command line:
/// it trusts its caller.
#[derive(Debug, Clone, Copy)]
pub struct RebuildDirectory;

/// How many recruiters and companies were filed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rebuilt {
    pub recruiters: usize,
    pub companies: usize,
}

impl<A, I, S> CommandHandler<RebuildDirectory> for DirectoryCommandHandler<A, I, S>
where
    A: AccountRepository,
    I: InvitationRepository,
    S: SearchIndex,
{
    type Output = Rebuilt;
    type Error = IdentityError;

    async fn handle(&self, _: RebuildDirectory) -> Result<Rebuilt, IdentityError> {
        let mut filed = Vec::new();
        let mut seen = HashSet::new();

        // The latest first: a recruiter's first invitation met is their latest.
        for invitation in self.invitations.all().await? {
            if !seen.insert(invitation.account()) {
                // An older company is still worth suggesting.
                if let Some(company) = invitation.company() {
                    filed.push(super::documents::company_document(company));
                }

                continue;
            }

            if let Some(recruiter) = self.accounts.find(invitation.account()).await? {
                filed.extend(documents(&recruiter, invitation.company()));
            }
        }

        let count = |index: &str| {
            filed
                .iter()
                .filter(|document| document.index == index)
                .map(|document| &document.id)
                .collect::<HashSet<_>>()
                .len()
        };
        let rebuilt = Rebuilt {
            recruiters: count(RECRUITERS),
            companies: count(COMPANIES),
        };
        self.index.clear(RECRUITERS).await?;
        self.index.clear(COMPANIES).await?;
        self.index.upsert(filed).await?;
        Ok(rebuilt)
    }
}
