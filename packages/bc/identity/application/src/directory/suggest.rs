use identity_domain::value_objects::AccountId;
use identity_domain::{AccountRepository, InvitationRepository};
use sk_kernel::{Actor, Grant, QueryHandler, SearchIndex, SearchQuery};
use uuid::Uuid;

use super::{COMPANIES, DirectoryQueryHandler, RECRUITERS};
use crate::IdentityError;

/// How many suggestions a field shows.
const SHOWN: u16 = 6;

/// The recruiters whose name, address or company begins with what the
/// owner types, best first: nothing under two letters.
#[derive(Debug, Clone)]
pub struct SuggestRecruiters {
    pub actor: Actor,
    pub text: String,
}

/// A recruiter, as the invitation form fills itself with them: the company
/// is that of their latest invitation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecruiterSuggestion {
    pub account: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub company: Option<String>,
}

impl<A, I, S> QueryHandler<SuggestRecruiters> for DirectoryQueryHandler<A, I, S>
where
    A: AccountRepository,
    I: InvitationRepository,
    S: SearchIndex,
{
    type Output = Vec<RecruiterSuggestion>;
    type Error = IdentityError;

    async fn handle(
        &self,
        query: SuggestRecruiters,
    ) -> Result<Vec<RecruiterSuggestion>, IdentityError> {
        query.actor.require(Grant::Owner)?;
        let search = SearchQuery {
            index: RECRUITERS,
            text: query.text,
            reader: query.actor,
            limit: SHOWN,
        };

        if !search.is_worth_running() {
            return Ok(Vec::new());
        }

        let mut suggestions = Vec::new();

        for hit in self.index.search(search).await? {
            // A document outliving its account is skipped, not an error.
            let Ok(id) = Uuid::parse_str(&hit.id) else {
                continue;
            };

            let Some(recruiter) = self.accounts.find(AccountId::from_uuid(id)).await? else {
                continue;
            };

            let latest = self.invitations.of_account(recruiter.id()).await?;
            let profile = recruiter.profile();
            suggestions.push(RecruiterSuggestion {
                account: id,
                first_name: profile.name.first_name().to_owned(),
                last_name: profile.name.last_name().to_owned(),
                email: profile.email.as_str().to_owned(),
                company: latest
                    .first()
                    .and_then(|invitation| invitation.company())
                    .map(str::to_owned),
            });
        }

        Ok(suggestions)
    }
}

/// The companies whose name begins with what the owner types.
#[derive(Debug, Clone)]
pub struct SuggestCompanies {
    pub actor: Actor,
    pub text: String,
}

impl<A, I, S> QueryHandler<SuggestCompanies> for DirectoryQueryHandler<A, I, S>
where
    A: AccountRepository,
    I: InvitationRepository,
    S: SearchIndex,
{
    type Output = Vec<String>;
    type Error = IdentityError;

    async fn handle(&self, query: SuggestCompanies) -> Result<Vec<String>, IdentityError> {
        query.actor.require(Grant::Owner)?;
        let search = SearchQuery {
            index: COMPANIES,
            text: query.text,
            reader: query.actor,
            limit: SHOWN,
        };

        if !search.is_worth_running() {
            return Ok(Vec::new());
        }

        let hits = self.index.search(search).await?;
        Ok(hits.into_iter().map(|hit| hit.title).collect())
    }
}
