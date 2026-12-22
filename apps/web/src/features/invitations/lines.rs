//! The invitations as the owner follows them, drawn from what was sent and
//! from the identity context's invitations.

use chrono::{DateTime, TimeDelta, Utc};
use identity_application::invitations::InvitationDto;

use super::{InvitationView, SpotRead};
use crate::server::applications::Sent;
use crate::shared::i18n::{Date, Moment};

impl InvitationView {
    /// Each invitation of `invitations`, with the visits and the reading
    /// of its recruiter, in the order given.
    pub(crate) fn lines(
        sent: &Sent,
        invitations: Vec<InvitationDto>,
        now: DateTime<Utc>,
    ) -> Vec<Self> {
        invitations
            .into_iter()
            .map(|invitation| {
                let from = sent
                    .iter()
                    .find(|(_, summary)| summary.id == invitation.resource);
                let mut visits: Vec<DateTime<Utc>> = from
                    .into_iter()
                    .flat_map(|(_, summary)| &summary.views)
                    .filter(|view| view.account == invitation.account)
                    .map(|view| view.viewed_at)
                    .collect();
                visits.sort_unstable();
                let mut downloads: Vec<DateTime<Utc>> = from
                    .into_iter()
                    .flat_map(|(_, summary)| &summary.downloads)
                    .filter(|download| download.account == invitation.account)
                    .map(|download| download.downloaded_at)
                    .collect();
                downloads.sort_unstable();
                Self {
                    downloads: downloads.into_iter().map(Moment::from).collect(),
                    recent: visits
                        .last()
                        .is_some_and(|last| now - *last < TimeDelta::days(7)),
                    visits: visits.into_iter().map(Moment::from).collect(),
                    reading: from
                        .map(|(_, summary)| SpotRead::of(summary, invitation.account))
                        .unwrap_or_default(),
                    presentation: from.map(|(presentation, _)| presentation.clone()),
                    label: from.map_or(invitation.label, |(_, summary)| summary.title.clone()),
                    id: invitation.id,
                    sent: invitation.resource.to_string(),
                    recruiter: invitation.recruiter,
                    email: invitation.email,
                    company: invitation.company,
                    invited: Date::from(invitation.created_at),
                    expires: Date::from(invitation.expires_at),
                    opened: invitation.opened_at.map(Date::from),
                    state: invitation.state.to_owned(),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use resume_application::sent::{DownloadDto, SentSummaryDto, ViewDto};
    use uuid::Uuid;

    use super::*;

    fn at(days_ago: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000, 0).expect("a moment") - TimeDelta::days(days_ago)
    }

    fn invitation(resource: Uuid, account: Uuid) -> InvitationDto {
        InvitationDto {
            id: "invitation".to_owned(),
            resource,
            label: "As invited".to_owned(),
            company: None,
            account,
            recruiter: "Ada Martin".to_owned(),
            email: "ada@acme.example".to_owned(),
            created_at: at(20),
            expires_at: at(-40),
            opened_at: Some(at(19)),
            state: "opened",
        }
    }

    #[test]
    fn each_line_holds_its_recruiter_s_visits_only_the_earliest_first() {
        let resource = Uuid::new_v4();
        let ada = Uuid::new_v4();
        let view = |account, days_ago| ViewDto {
            account,
            viewed_at: at(days_ago),
        };
        let sent: Sent = vec![(
            "presentation".to_owned(),
            SentSummaryDto {
                id: resource,
                title: "Backend at Acme".to_owned(),
                sent_at: at(20),
                views: vec![view(ada, 2), view(Uuid::new_v4(), 1), view(ada, 19)],
                downloads: vec![DownloadDto {
                    account: ada,
                    downloaded_at: at(2),
                }],
                spots: Vec::new(),
                readings: Vec::new(),
            },
        )];

        let lines = InvitationView::lines(
            &sent,
            vec![invitation(resource, ada), invitation(Uuid::new_v4(), ada)],
            at(0),
        );

        assert_eq!(lines[0].visits, [Moment::from(at(19)), Moment::from(at(2))]);
        assert_eq!(lines[0].downloads, [Moment::from(at(2))]);
        assert!(lines[0].recent);
        assert_eq!(lines[0].label, "Backend at Acme");
        assert_eq!(lines[0].presentation.as_deref(), Some("presentation"));
        // What was sent from a removed presentation keeps the invitation's label.
        assert_eq!(lines[1].visits, []);
        assert_eq!(lines[1].label, "As invited");
        assert_eq!(lines[1].presentation, None);
    }
}
