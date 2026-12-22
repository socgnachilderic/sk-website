//! The presentations as the list shows them: each with what came of its
//! invitations.

use serde::{Deserialize, Serialize};

use super::PresentationView;
use crate::shared::i18n::Moment;

/// A presentation in the list, with its invitations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PresentationLine {
    pub(crate) presentation: PresentationView,
    /// Recruiters invited to what was sent from it.
    pub(crate) invitations: usize,
    /// Those of them who opened their invitation.
    pub(crate) opened: usize,
    /// Those whose access still lasts.
    pub(crate) live: usize,
    /// The latest reading, and who read it.
    pub(crate) last_read: Option<(Moment, String)>,
}

impl PresentationLine {
    /// Whether `query` is found in its title.
    #[cfg(feature = "ssr")]
    pub(crate) fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty() || self.presentation.title.to_lowercase().contains(&query)
    }
}

#[cfg(feature = "ssr")]
mod draw {
    use identity_application::invitations::InvitationDto;
    use resume_application::presentation::PresentationDto;

    use super::PresentationLine;
    use crate::features::presentations::PresentationView;
    use crate::server::applications::Sent;
    use crate::shared::i18n::Moment;

    impl PresentationLine {
        /// Each presentation, in the order given, with what came of the
        /// invitations to what was sent from it.
        pub(crate) fn lines(
            presentations: Vec<PresentationDto>,
            sent: &Sent,
            invitations: &[InvitationDto],
        ) -> Vec<Self> {
            presentations
                .into_iter()
                .map(|presentation| {
                    let versions: Vec<_> = sent
                        .iter()
                        .filter(|(from, _)| *from == presentation.id)
                        .map(|(_, summary)| summary)
                        .collect();
                    let invited: Vec<&InvitationDto> = invitations
                        .iter()
                        .filter(|invitation| {
                            versions
                                .iter()
                                .any(|version| version.id == invitation.resource)
                        })
                        .collect();
                    let last_read = versions
                        .iter()
                        .flat_map(|version| &version.views)
                        .max_by_key(|view| view.viewed_at)
                        .map(|view| {
                            let reader = invited
                                .iter()
                                .find(|invitation| invitation.account == view.account)
                                .map(|invitation| invitation.recruiter.clone())
                                .unwrap_or_default();
                            (Moment::from(view.viewed_at), reader)
                        });
                    Self {
                        invitations: invited.len(),
                        opened: invited
                            .iter()
                            .filter(|invitation| invitation.opened_at.is_some())
                            .count(),
                        live: invited
                            .iter()
                            .filter(|invitation| matches!(invitation.state, "sent" | "opened"))
                            .count(),
                        last_read,
                        presentation: PresentationView::from(presentation),
                    }
                })
                .collect()
        }
    }
}
