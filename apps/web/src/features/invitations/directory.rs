#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! What the invitation form suggests as the owner types: recruiters
//! already invited, and the companies they were invited for.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::shared::error::AppError;

/// A recruiter the form can fill itself with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RecruiterChoice {
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) email: String,
    pub(crate) company: Option<String>,
}

impl RecruiterChoice {
    /// « Grace Hopper ».
    pub(crate) fn name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    /// « Initech · grace@initech.com », or the address alone.
    pub(crate) fn detail(&self) -> String {
        match &self.company {
            Some(company) => format!("{company} · {}", self.email),
            None => self.email.clone(),
        }
    }
}

/// The recruiters whose name, address or company begins with `text`.
#[server]
pub(crate) async fn suggest_recruiters(text: String) -> Result<Vec<RecruiterChoice>, AppError> {
    use identity_application::directory::SuggestRecruiters;
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    let found = app_state()?
        .directory
        .handle(SuggestRecruiters {
            actor: actor().await?,
            text,
        })
        .await
        .map_err(|error| failure(error, "suggest recruiters"))?;
    Ok(found
        .into_iter()
        .map(|recruiter| RecruiterChoice {
            first_name: recruiter.first_name,
            last_name: recruiter.last_name,
            email: recruiter.email,
            company: recruiter.company,
        })
        .collect())
}

/// The companies whose name begins with `text`.
#[server]
pub(crate) async fn suggest_companies(text: String) -> Result<Vec<String>, AppError> {
    use identity_application::directory::SuggestCompanies;
    use sk_kernel::QueryHandler;

    use super::api::failure;
    use crate::server::session::{actor, app_state};

    app_state()?
        .directory
        .handle(SuggestCompanies {
            actor: actor().await?,
            text,
        })
        .await
        .map_err(|error| failure(error, "suggest companies"))
}
