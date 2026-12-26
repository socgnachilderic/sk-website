use chrono::{DateTime, Utc};
use identity_domain::Account;
use identity_domain::access::LinkPurpose;
use identity_domain::invitation::Invitation;
use sk_kernel::Language;
use uuid::Uuid;

use crate::IssuedSecret;

/// An invitation as the owner follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitationDto {
    pub id: String,
    pub resource: Uuid,
    pub label: String,
    pub company: Option<String>,
    /// The recruiter's account.
    pub account: Uuid,
    pub recruiter: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub opened_at: Option<DateTime<Utc>>,
    /// `sent`, `opened`, `expired` or `revoked`.
    pub state: &'static str,
}

impl InvitationDto {
    pub(crate) fn new(invitation: &Invitation, recruiter: &Account, now: DateTime<Utc>) -> Self {
        let profile = recruiter.profile();
        Self {
            id: invitation.id().to_string(),
            resource: invitation.resource(),
            label: invitation.label().to_owned(),
            company: invitation.company().map(str::to_owned),
            account: *recruiter.id().as_uuid(),
            recruiter: format!("{} {}", profile.name.first_name(), profile.name.last_name()),
            email: profile.email.to_string(),
            created_at: invitation.created_at(),
            expires_at: invitation.expires_at(),
            opened_at: invitation.opened_at(),
            state: invitation.state(now).code(),
        }
    }
}

/// An invitation as the recruiter sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecruiterInvitationDto {
    pub resource: Uuid,
    pub label: String,
    pub expires_at: DateTime<Utc>,
    pub state: &'static str,
}

/// What an account may do with a resource it may have been invited to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitationAccess {
    Granted,
    Expired,
    Revoked,
    None,
}

/// What a sign-in link would do, shown before it is used: a mail scanner
/// following the link must not spend it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkPreview {
    pub purpose: LinkPurpose,
    pub first_name: String,
    pub language: Language,
    pub target: Option<Uuid>,
}

/// A link used: the session it opened, and where it leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedLink {
    pub session: IssuedSecret,
    pub language: Language,
    pub purpose: LinkPurpose,
    pub target: Option<Uuid>,
}
