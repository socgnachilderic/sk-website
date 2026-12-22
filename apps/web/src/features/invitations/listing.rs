//! What the invitations may be filtered and sorted by, and how the server
//! does it.

use crate::features::listing::ListShape;

/// Those whose access lasts, those over or withdrawn, or every one; the
/// columns sort by recruiter or by the end of the access.
pub(crate) const SHAPE: ListShape = ListShape {
    filters: &["live", "ended", "all"],
    sorts: &["recruiter", "access"],
};

#[cfg(feature = "ssr")]
pub(crate) use serve::RULES;

#[cfg(feature = "ssr")]
mod serve {
    use std::str::FromStr;

    use sk_kernel::Sort;

    use super::SHAPE;
    use crate::features::invitations::InvitationView;
    use crate::features::listing::Rules;

    /// What the invitations may be sorted by.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum InvitationField {
        Sent,
        Recruiter,
        /// When the access ends.
        Access,
    }

    impl FromStr for InvitationField {
        type Err = ();

        fn from_str(text: &str) -> Result<Self, ()> {
            match text {
                "sent" => Ok(Self::Sent),
                "recruiter" => Ok(Self::Recruiter),
                "access" => Ok(Self::Access),
                _ => Err(()),
            }
        }
    }

    pub(crate) const RULES: Rules<InvitationView, InvitationField> = Rules {
        shape: SHAPE,
        keeps: |invitation, state| match state {
            "live" => invitation.is_live(),
            "ended" => !invitation.is_live(),
            _ => true,
        },
        matches: |invitation, text| invitation.matches(text),
        // The latest sent first.
        default_sort: Sort::descending(InvitationField::Sent),
        compare: |a, b, field| match field {
            InvitationField::Sent => a.invited.cmp(&b.invited),
            InvitationField::Recruiter => {
                a.recruiter.to_lowercase().cmp(&b.recruiter.to_lowercase())
            }
            InvitationField::Access => a.expires.cmp(&b.expires),
        },
    };
}
