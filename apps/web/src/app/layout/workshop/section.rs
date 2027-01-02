//! The workshop's nomenclature: every section of the administration, its
//! group, its icon and its page. A section without a page is not delivered
//! yet: the sidebar shows it, marked as coming.

use icondata_core::Icon;
use icondata_lu::{
    LuBookOpen, LuBriefcaseBusiness, LuBuilding2, LuCalendarClock, LuCpu, LuFileText, LuFolder,
    LuHistory, LuInbox, LuLayoutDashboard, LuMessageSquareText, LuPenLine, LuQuote, LuRoute,
    LuShare2, LuShieldCheck, LuUser, LuUsers,
};

use crate::app::routes::Page;
use crate::i18n::{Locale, td_string};

/// A heading of the sidebar, grouping sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    Hiring,
    Clients,
    Path,
    Portfolio,
    Contents,
    Settings,
}

impl Group {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 6] = [
        Self::Hiring,
        Self::Clients,
        Self::Path,
        Self::Portfolio,
        Self::Contents,
        Self::Settings,
    ];

    /// The groups the sidebar lists. The settings belong to the owner, so
    /// they open from the account menu at its foot.
    pub(crate) const SIDEBAR: [Self; 5] = [
        Self::Hiring,
        Self::Clients,
        Self::Path,
        Self::Portfolio,
        Self::Contents,
    ];

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Hiring => td_string!(locale, admin.groups.hiring),
            Self::Clients => td_string!(locale, admin.groups.clients),
            Self::Path => td_string!(locale, admin.groups.path),
            Self::Portfolio => td_string!(locale, admin.groups.portfolio),
            Self::Contents => td_string!(locale, admin.groups.contents),
            Self::Settings => td_string!(locale, admin.groups.settings),
        }
    }

    pub(crate) fn sections(self) -> impl Iterator<Item = Section> {
        Section::ALL
            .into_iter()
            .filter(move |section| section.group() == Some(self))
    }
}

/// A section of the administration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Section {
    Dashboard,
    /// The presentations and the invitations sending them, as two tabs.
    Applications,
    Recruiters,
    /// What prospects ask for.
    Requests,
    /// The organisations and their people.
    Clients,
    Catalogue,
    Profile,
    CaseStudies,
    Technologies,
    Reading,
    Epigraphs,
    /// The publications put forward on the home page.
    Posts,
    Articles,
    /// The readers' comments.
    Comments,
    /// The site's own pages: home, method, about, services.
    Pages,
    Availability,
    Security,
    /// The journal of the owner's changes.
    Journal,
}

impl Section {
    pub(crate) const ALL: [Self; 18] = [
        Self::Dashboard,
        Self::Applications,
        Self::Recruiters,
        Self::Requests,
        Self::Clients,
        Self::Catalogue,
        Self::Profile,
        Self::CaseStudies,
        Self::Technologies,
        Self::Reading,
        Self::Epigraphs,
        Self::Posts,
        Self::Articles,
        Self::Comments,
        Self::Pages,
        Self::Availability,
        Self::Security,
        Self::Journal,
    ];

    /// The heading it sits under; the dashboard stands alone at the top.
    pub(crate) fn group(self) -> Option<Group> {
        match self {
            Self::Dashboard => None,
            Self::Applications | Self::Recruiters => Some(Group::Hiring),
            Self::Requests | Self::Clients => Some(Group::Clients),
            Self::Catalogue | Self::Profile => Some(Group::Path),
            Self::CaseStudies | Self::Technologies => Some(Group::Portfolio),
            Self::Reading
            | Self::Epigraphs
            | Self::Posts
            | Self::Articles
            | Self::Comments
            | Self::Pages => Some(Group::Contents),
            Self::Availability | Self::Security | Self::Journal => Some(Group::Settings),
        }
    }

    /// Its page, once delivered.
    pub(crate) fn page(self) -> Option<Page> {
        match self {
            Self::Dashboard => Some(Page::Admin),
            Self::Applications => Some(Page::AdminPresentations),
            Self::Availability => Some(Page::AdminAvailability),
            Self::Security => Some(Page::Account),
            Self::Articles => Some(Page::AdminArticles),
            Self::Comments => Some(Page::AdminComments),
            Self::CaseStudies => Some(Page::AdminCaseStudies),
            Self::Journal => Some(Page::AdminJournal),
            Self::Requests => Some(Page::AdminRequests),
            Self::Clients => Some(Page::AdminClients),
            Self::Catalogue => Some(Page::AdminCatalogue),
            Self::Profile => Some(Page::AdminProfile),
            Self::Reading => Some(Page::AdminReading),
            Self::Epigraphs => Some(Page::AdminQuotes),
            Self::Posts => Some(Page::AdminPosts),
            Self::Pages => Some(Page::AdminPages),
            Self::Recruiters | Self::Technologies => None,
        }
    }

    pub(crate) fn icon(self) -> Icon {
        match self {
            Self::Dashboard => LuLayoutDashboard,
            Self::Applications => LuBriefcaseBusiness,
            Self::Recruiters => LuUsers,
            Self::Requests => LuInbox,
            Self::Clients => LuBuilding2,
            Self::Catalogue => LuRoute,
            Self::Profile => LuUser,
            Self::CaseStudies => LuFolder,
            Self::Technologies => LuCpu,
            Self::Reading => LuBookOpen,
            Self::Epigraphs => LuQuote,
            Self::Posts => LuShare2,
            Self::Articles => LuPenLine,
            Self::Comments => LuMessageSquareText,
            Self::Pages => LuFileText,
            Self::Availability => LuCalendarClock,
            Self::Security => LuShieldCheck,
            Self::Journal => LuHistory,
        }
    }

    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Dashboard => td_string!(locale, admin.sections.dashboard),
            Self::Applications => td_string!(locale, admin.sections.applications),
            Self::Recruiters => td_string!(locale, admin.sections.recruiters),
            Self::Requests => td_string!(locale, admin.sections.requests),
            Self::Clients => td_string!(locale, admin.sections.clients),
            Self::Catalogue => td_string!(locale, admin.sections.catalogue),
            Self::Profile => td_string!(locale, admin.sections.profile),
            Self::CaseStudies => td_string!(locale, admin.sections.case_studies),
            Self::Technologies => td_string!(locale, admin.sections.technologies),
            Self::Reading => td_string!(locale, admin.sections.reading),
            Self::Epigraphs => td_string!(locale, admin.sections.epigraphs),
            Self::Posts => td_string!(locale, admin.sections.posts),
            Self::Articles => td_string!(locale, admin.sections.articles),
            Self::Comments => td_string!(locale, admin.sections.comments),
            Self::Pages => td_string!(locale, admin.sections.pages),
            Self::Availability => td_string!(locale, admin.sections.availability),
            Self::Security => td_string!(locale, admin.sections.security),
            Self::Journal => td_string!(locale, admin.sections.journal),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_but_the_dashboard_sits_in_one_group() {
        for section in Section::ALL {
            let groups = Group::ALL
                .into_iter()
                .filter(|group| group.sections().any(|s| s == section))
                .count();
            let expected = usize::from(section != Section::Dashboard);
            assert_eq!(groups, expected, "{section:?}");
        }
    }

    #[test]
    fn the_settings_open_from_the_account_menu_only() {
        assert!(!Group::SIDEBAR.contains(&Group::Settings));
        let others = Group::ALL
            .into_iter()
            .filter(|group| *group != Group::Settings);
        assert!(others.eq(Group::SIDEBAR));
    }

    #[test]
    fn a_delivered_section_leads_to_a_private_page() {
        for page in Section::ALL.into_iter().filter_map(Section::page) {
            assert!(!page.is_public(), "{page:?}");
        }
    }
}
