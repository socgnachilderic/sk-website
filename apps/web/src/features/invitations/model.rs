use serde::{Deserialize, Serialize};

use crate::i18n::Locale;
use crate::shared::i18n::{Date, Moment};

/// An invitation as the owner follows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct InvitationView {
    pub(crate) id: String,
    /// The presentation as it was sent: the address the recruiter opens.
    pub(crate) sent: String,
    /// The presentation it was sent from, while it exists.
    pub(crate) presentation: Option<String>,
    /// The presentation's title when it was sent.
    pub(crate) label: String,
    pub(crate) recruiter: String,
    pub(crate) email: String,
    pub(crate) company: Option<String>,
    pub(crate) invited: Date,
    pub(crate) expires: Date,
    pub(crate) opened: Option<Date>,
    /// Each time the recruiter read it, the earliest first.
    pub(crate) visits: Vec<Moment>,
    /// Each time the recruiter downloaded it as a PDF, the earliest first.
    pub(crate) downloads: Vec<Moment>,
    /// They came back within the last week.
    pub(crate) recent: bool,
    /// The time they spent on each part, in reading order.
    pub(crate) reading: Vec<SpotRead>,
    /// `sent`, `opened`, `expired` or `revoked`.
    pub(crate) state: String,
}

/// The time a recruiter spent on a part of a presentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SpotRead {
    /// `hook`, `profile`, `item` or `project`.
    pub(crate) kind: String,
    /// Empty for the hook.
    pub(crate) title: String,
    pub(crate) seconds: u32,
    /// Times the project was opened from it.
    pub(crate) opens: u32,
}

impl SpotRead {
    /// What `account` read of `sent`, part by part, in reading order.
    #[cfg(feature = "ssr")]
    pub(crate) fn of(
        sent: &resume_application::sent::SentSummaryDto,
        account: uuid::Uuid,
    ) -> Vec<Self> {
        sent.spots
            .iter()
            .map(|spot| {
                let (seconds, opens) = sent
                    .readings
                    .iter()
                    .filter(|reading| reading.account == account && reading.spot == spot.spot)
                    .fold((0, 0), |(seconds, opens), reading| {
                        (seconds + reading.seconds, opens + reading.opens)
                    });
                Self {
                    kind: spot.kind.to_owned(),
                    title: spot.title.clone(),
                    seconds,
                    opens,
                }
            })
            .collect()
    }
}

impl InvitationView {
    /// Whether the recruiter may read it now.
    pub(crate) fn is_live(&self) -> bool {
        matches!(self.state.as_str(), "sent" | "opened")
    }

    /// Whether `query` names the recruiter, their company or their address.
    #[cfg(feature = "ssr")]
    pub(crate) fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || [
                Some(self.recruiter.as_str()),
                self.company.as_deref(),
                Some(self.email.as_str()),
            ]
            .into_iter()
            .flatten()
            .any(|text| text.to_lowercase().contains(&query))
    }
}

/// What a recruiter was invited to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct MyInvitationView {
    pub(crate) sent: String,
    pub(crate) label: String,
    pub(crate) expires: Date,
    pub(crate) live: bool,
}

/// A link opened in this browser and not used yet: who it signs in, and
/// whether it opens an invitation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EntryView {
    pub(crate) first_name: String,
    pub(crate) invitation: bool,
}

/// One part of a sent presentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SentPart {
    Item {
        kind: String,
        title: String,
        subtitle: Option<String>,
        organisation: Option<String>,
        place: Option<String>,
        /// `YYYY-MM`.
        started: Option<String>,
        ended: Option<String>,
        summary: Option<String>,
        highlights: Vec<String>,
    },
    Project {
        slug: String,
        title: String,
        tagline: String,
        started: String,
        technologies: Vec<String>,
    },
}

/// A presentation as it was sent, ready to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SentPresentationView {
    /// The snapshot's identifier, which the reading reports name.
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) language: Locale,
    pub(crate) sent: Date,
    pub(crate) hook: Option<String>,
    pub(crate) profile_title: Option<String>,
    pub(crate) profile_tagline: Option<String>,
    pub(crate) profile_summary: Option<String>,
    pub(crate) parts: Vec<SentPart>,
    /// The owner's phone, for its reader: the owner or an invited recruiter.
    pub(crate) phone: Option<String>,
}

/// What the reader of a presentation's address gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum SentView {
    Readable(Box<SentPresentationView>),
    /// Not signed in: a link opened in this browser may sign them in.
    SignInRequired(Option<EntryView>),
    Expired,
    Revoked,
    NotFound,
}

#[cfg(feature = "ssr")]
mod convert {
    use resume_application::sent::SentPresentationDto;
    use resume_domain::{SentSection, SnapshotContent};

    use super::{SentPart, SentPresentationView};
    use crate::i18n::Locale;
    use crate::shared::i18n::Date;

    impl From<SentPresentationDto> for SentPresentationView {
        fn from(dto: SentPresentationDto) -> Self {
            Self::of(
                dto.id,
                dto.title,
                dto.language.into(),
                Date::from(dto.sent_at),
                dto.content,
            )
        }
    }

    impl SentPresentationView {
        /// `content` as the recruiter reads it.
        pub(crate) fn of(
            id: String,
            title: String,
            language: Locale,
            sent: Date,
            content: SnapshotContent,
        ) -> Self {
            let profile = content.profile;
            Self {
                id,
                title,
                language,
                sent,
                hook: content.hook,
                profile_title: profile.as_ref().map(|profile| profile.title.clone()),
                profile_tagline: profile.as_ref().map(|profile| profile.tagline.clone()),
                profile_summary: profile.map(|profile| profile.summary),
                parts: content
                    .sections
                    .into_iter()
                    .map(|section| match section {
                        SentSection::Item(item) => SentPart::Item {
                            kind: item.kind,
                            title: item.title,
                            subtitle: item.subtitle,
                            organisation: item.organisation,
                            place: item.place,
                            started: item.started,
                            ended: item.ended,
                            summary: item.summary,
                            highlights: item.highlights,
                        },
                        SentSection::Project(project) => SentPart::Project {
                            slug: project.slug,
                            title: project.title,
                            tagline: project.tagline,
                            started: project.started,
                            technologies: project.technologies,
                        },
                    })
                    .collect(),
                phone: None,
            }
        }
    }
}
