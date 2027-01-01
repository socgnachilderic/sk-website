//! The route table: every page and its address in each language.
//!
//! An address is the language, the router's `:lang` parameter, followed by
//! the same English segments in every language: `/fr/client-space`,
//! `/en/client-space`. Components never write a path by hand, they ask this
//! table. The router in [`super::root`] declares each page once under
//! `:lang`; a test checks that it serves every address of the table.

use crate::i18n::Locale;

/// A section of the home page, reached by its anchor. Like the segments of
/// the addresses, anchors are the same in both languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HomeSection {
    Work,
    Path,
    Method,
    Contact,
}

impl HomeSection {
    pub(crate) fn anchor(self) -> &'static str {
        match self {
            Self::Work => "projects",
            Self::Path => "path",
            Self::Method => "method",
            Self::Contact => "contact",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Home,
    /// The list of projects, filtered by `?technology=…&kind=…`.
    Projects,
    /// The résumé, told from an angle by `?angle=…`.
    Resume,
    /// The articles, filtered by `?topic=…`.
    Articles,
    /// The programming workshops, filtered by `?topic=…`.
    Workshops,
    /// How the owner leads a project, from the need to production.
    Method,
    /// The reading notebook: books and the passage kept from each.
    Reading,
    /// The owner, told at length; found once published.
    About,
    /// What the owner offers clients; found once published.
    Services,
    /// What clients say of the collaboration; found once one is published.
    Testimonials,
    /// The form a prospect describes their need with.
    Contact,
    /// Who publishes the site, who hosts it, and the rights on its work.
    Legal,
    /// What the site keeps about its visitors, and for how long.
    Privacy,
    /// Where a client follows their project, or signs in to.
    ClientSpace,
    /// Where a visitor becomes a member.
    Join,
    /// The owner's workshop. Its addresses, all under `admin`, answer anyone
    /// else as if they did not exist.
    Admin,
    /// Where everyone signs in, the owner too: nothing in it tells of the
    /// workshop.
    SignIn,
    SetUp,
    Account,
    AdminAvailability,
    /// The presentations the owner prepares for applications.
    AdminPresentations,
    /// The owner's articles, drafts included.
    AdminArticles,
    /// The owner's workshops, drafts included.
    AdminWorkshops,
    /// The topics articles are filed under.
    AdminTopics,
    AdminInvitations,
    /// The case studies, whose text the owner rewrites.
    AdminCaseStudies,
    /// The catalogue the résumé is drawn from.
    AdminCatalogue,
    /// The owner's profile, at the head of the résumé.
    AdminProfile,
    /// The quotes, and the step of the journey each illustrates.
    AdminQuotes,
    /// The books of the reading notebook.
    AdminReading,
    /// The publications put forward on the home page.
    AdminPosts,
    /// The site's own pages, whose words the owner writes.
    AdminPages,
    /// What prospects asked for.
    AdminRequests,
    /// The organisations the owner works for, and their people.
    AdminClients,
    /// The readers' comments, to accept, hide or remove.
    AdminComments,
    /// The journal of the owner's changes.
    AdminJournal,
}

impl Page {
    #[cfg(any(test, feature = "ssr"))]
    pub(crate) const ALL: [Self; 36] = [
        Self::Home,
        Self::Projects,
        Self::Resume,
        Self::Articles,
        Self::Workshops,
        Self::Method,
        Self::Reading,
        Self::About,
        Self::Services,
        Self::Testimonials,
        Self::Contact,
        Self::Legal,
        Self::Privacy,
        Self::ClientSpace,
        Self::Join,
        Self::Admin,
        Self::SignIn,
        Self::SetUp,
        Self::Account,
        Self::AdminAvailability,
        Self::AdminPresentations,
        Self::AdminArticles,
        Self::AdminWorkshops,
        Self::AdminTopics,
        Self::AdminInvitations,
        Self::AdminCaseStudies,
        Self::AdminCatalogue,
        Self::AdminProfile,
        Self::AdminQuotes,
        Self::AdminReading,
        Self::AdminPosts,
        Self::AdminPages,
        Self::AdminRequests,
        Self::AdminClients,
        Self::AdminComments,
        Self::AdminJournal,
    ];

    /// The address within a language, as the router declares it under
    /// `:lang`: `""` for the home page.
    pub(crate) const fn segments(self) -> &'static str {
        match self {
            Self::Home => "",
            Self::Projects => "projects",
            Self::Resume => "resume",
            Self::Articles => "articles",
            Self::Workshops => "workshops",
            Self::Method => "method",
            Self::Reading => "reading",
            Self::About => "about",
            Self::Services => "services",
            Self::Testimonials => "testimonials",
            Self::Contact => "contact",
            Self::Legal => "legal",
            Self::Privacy => "privacy",
            Self::ClientSpace => "client-space",
            Self::Join => "join",
            Self::Admin => "admin",
            Self::SignIn => "sign-in",
            Self::SetUp => "setup",
            Self::Account => "account",
            Self::AdminAvailability => "admin/availability",
            Self::AdminPresentations => "admin/presentations",
            Self::AdminArticles => "admin/articles",
            Self::AdminWorkshops => "admin/workshops",
            Self::AdminTopics => "admin/topics",
            Self::AdminInvitations => "admin/invitations",
            Self::AdminCaseStudies => "admin/case-studies",
            Self::AdminCatalogue => "admin/catalogue",
            Self::AdminProfile => "admin/profile",
            Self::AdminQuotes => "admin/quotes",
            Self::AdminReading => "admin/reading",
            Self::AdminPosts => "admin/posts",
            Self::AdminPages => "admin/pages",
            Self::AdminRequests => "admin/requests",
            Self::AdminClients => "admin/clients",
            Self::AdminComments => "admin/comments",
            Self::AdminJournal => "admin/journal",
        }
    }

    /// The page's address in a language.
    pub(crate) fn path(self, lang: Locale) -> String {
        localized(lang, self.segments())
    }

    /// Whether search engines may list the page: the public ones only, not
    /// signing in nor what lies behind it.
    #[cfg(any(test, feature = "ssr"))]
    pub(crate) fn is_public(self) -> bool {
        matches!(
            self,
            Self::Home
                | Self::Projects
                | Self::Resume
                | Self::Articles
                | Self::Workshops
                | Self::Method
                | Self::Reading
                | Self::About
                | Self::Services
                | Self::Testimonials
                | Self::Contact
                | Self::Legal
                | Self::Privacy
        )
    }

    /// Whether crawlers are asked to keep away: the private pages, except the
    /// workshop, whose addresses are told to nobody.
    #[cfg(feature = "ssr")]
    pub(crate) fn is_told_to_crawlers(self) -> bool {
        !self.is_public() && !in_workshop(self.segments())
    }

    /// The page at an address within its language, if the table knows it.
    #[cfg(any(test, feature = "ssr"))]
    fn at(segments: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|page| page.segments() == segments)
    }
}

/// A page about one thing named by its slug or its identifier: a case
/// study, a technology, an article, a presentation being prepared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Detail {
    CaseStudy,
    Technology,
    /// An article in one language: its slug differs from one language to
    /// the other.
    Article,
    /// A workshop in one language, like an article.
    Workshop,
    /// What a client said, where readers comment it, by its identifier.
    Testimonial,
    AdminPresentation,
    /// An article or a workshop in the editor, by its identifier.
    AdminArticle,
    /// The text of a case study in the editor.
    AdminCaseStudy,
    /// One of the site's own pages in its editor, by its name.
    AdminPage,
    /// A client's project, led by the owner, by its identifier.
    AdminProject,
    /// The same project, followed by the organisation it is done for.
    ClientProject,
    /// A presentation as it was sent, read by the recruiter invited to it.
    Presentation,
}

impl Detail {
    #[cfg(all(test, feature = "ssr"))]
    pub(crate) const ALL: [Self; 12] = [
        Self::CaseStudy,
        Self::Technology,
        Self::Article,
        Self::Workshop,
        Self::Testimonial,
        Self::AdminPresentation,
        Self::AdminArticle,
        Self::AdminCaseStudy,
        Self::AdminPage,
        Self::AdminProject,
        Self::ClientProject,
        Self::Presentation,
    ];

    /// The section the slug follows, as the router declares it under `:lang`.
    pub(crate) const fn section(self) -> &'static str {
        match self {
            Self::CaseStudy => "projects",
            Self::Technology => "technologies",
            Self::Article => "articles",
            Self::Workshop => "workshops",
            Self::Testimonial => "testimonials",
            Self::AdminPresentation => "admin/presentations",
            Self::AdminArticle => "admin/articles",
            Self::AdminCaseStudy => "admin/case-studies",
            Self::AdminPage => "admin/pages",
            Self::AdminProject => "admin/clients",
            Self::ClientProject => "client-space",
            Self::Presentation => "presentation",
        }
    }

    pub(crate) fn path(self, lang: Locale, slug: &str) -> String {
        localized(lang, &format!("{}/{slug}", self.section()))
    }

    /// An editor's address, open at the text in one language.
    pub(crate) fn path_in_text(self, lang: Locale, slug: &str, text: Locale) -> String {
        format!("{}?language={text}", self.path(lang, slug))
    }
}

/// Whether an address, its language taken off, is the workshop's.
#[cfg(any(test, feature = "ssr", feature = "hydrate"))]
pub(crate) fn in_workshop(segments: &str) -> bool {
    segments == Page::Admin.segments()
        || segments
            .strip_prefix(Page::Admin.segments())
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Signing in, then on to a page of the workshop: what the owner's emails
/// link to, since the workshop itself does not answer who is signed out.
#[cfg(any(test, feature = "ssr"))]
pub(crate) fn through_sign_in(lang: Locale, workshop: &str) -> String {
    format!("{}?next={workshop}", Page::SignIn.path(lang))
}

/// Where `next` leads, if it is a page of the workshop: never another site.
#[cfg(any(test, feature = "ssr"))]
pub(crate) fn next_in_workshop(next: &str) -> Option<&str> {
    let path = next.split(['?', '#']).next()?;
    let (_, segments) = split_language(path)?;
    in_workshop(segments).then_some(next)
}

/// An address in a language: the language, then the segments, the same in
/// every language.
fn localized(lang: Locale, segments: &str) -> String {
    if segments.is_empty() {
        format!("/{lang}")
    } else {
        format!("/{lang}/{segments}")
    }
}

/// The language an address starts with, and the segments after it, without
/// their trailing slash.
pub(crate) fn split_language(path: &str) -> Option<(Locale, &str)> {
    let path = path.strip_prefix('/')?;
    let (lang, segments) = path.split_once('/').unwrap_or((path, ""));
    Some((lang.parse().ok()?, segments.trim_end_matches('/')))
}

/// The address of the page on screen in another language: the same segments
/// under the other language.
pub(crate) fn in_language(path: &str, lang: Locale) -> String {
    let segments = split_language(path).map_or_else(|| path.trim_matches('/'), |(_, rest)| rest);
    localized(lang, segments)
}

/// The list of projects filtered by a technology, a kind, or both.
pub(crate) fn projects_filtered(
    lang: Locale,
    technology: Option<&str>,
    kind: Option<&str>,
) -> String {
    let mut path = Page::Projects.path(lang);
    let mut separator = '?';

    for (name, value) in [("technology", technology), ("kind", kind)] {
        if let Some(value) = value {
            path.push(separator);
            path.push_str(name);
            path.push('=');
            path.push_str(value);
            separator = '&';
        }
    }

    path
}

/// A list of writings (`Articles`, `Workshops`), those filed under a topic or
/// all of them.
pub(crate) fn filed_under(list: Page, lang: Locale, topic: Option<&str>) -> String {
    match topic {
        Some(topic) => format!("{}?topic={topic}", list.path(lang)),
        None => list.path(lang),
    }
}

/// The résumé, at the skill that leads to a technology.
pub(crate) fn resume_skill(lang: Locale, skill: &str) -> String {
    format!("{}#skill-{skill}", Page::Resume.path(lang))
}

/// The notebook, at one book.
pub(crate) fn reading_book(lang: Locale, anchor: &str) -> String {
    format!("{}#{anchor}", Page::Reading.path(lang))
}

/// The page a public address shows, without its language, as the traffic
/// counts it: `/` for the home page, `/projects/sk-website` for a case
/// study. `None` for a private page or an address the site does not serve.
#[cfg(any(test, feature = "ssr"))]
pub(crate) fn counted_page(path: &str) -> Option<String> {
    let (_, segments) = split_language(path)?;

    if let Some(page) = Page::at(segments) {
        return page.is_public().then(|| format!("/{segments}"));
    }

    let (section, slug) = segments.split_once('/')?;
    let slug_like = !slug.is_empty()
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    (matches!(
        section,
        "projects" | "technologies" | "articles" | "workshops" | "testimonials"
    ) && slug_like)
        .then(|| format!("/{segments}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_pages_are_indexed() {
        let public: Vec<Page> = Page::ALL
            .into_iter()
            .filter(|page| page.is_public())
            .collect();
        assert_eq!(
            public,
            [
                Page::Home,
                Page::Projects,
                Page::Resume,
                Page::Articles,
                Page::Workshops,
                Page::Method,
                Page::Reading,
                Page::About,
                Page::Services,
                Page::Testimonials,
                Page::Contact,
                Page::Legal,
                Page::Privacy,
            ]
        );
    }

    #[test]
    fn signing_in_leads_on_to_the_workshop_only() {
        let requests = Page::AdminRequests.path(Locale::fr);
        assert_eq!(
            through_sign_in(Locale::fr, &requests),
            "/fr/sign-in?next=/fr/admin/requests"
        );

        for led in [requests.as_str(), "/en/admin/clients/42?view=messages"] {
            assert_eq!(next_in_workshop(led), Some(led));
        }

        for elsewhere in [
            "https://example.com/fr/admin",
            "//example.com/fr/admin",
            "/fr/administration",
            "/fr/projects",
            "",
        ] {
            assert_eq!(next_in_workshop(elsewhere), None, "{elsewhere}");
        }
    }

    #[test]
    fn an_address_starts_with_its_language() {
        for page in Page::ALL {
            for lang in Locale::ALL {
                assert_eq!(
                    split_language(&page.path(lang)),
                    Some((lang, page.segments())),
                    "{page:?}"
                );
            }
        }

        assert_eq!(
            Detail::CaseStudy.path(Locale::fr, "sk-website"),
            "/fr/projects/sk-website"
        );
        assert_eq!(split_language("/fr/"), Some((Locale::fr, "")));
        assert_eq!(split_language("/french/projects"), None);
        assert_eq!(split_language("/"), None);
    }

    #[test]
    fn another_language_keeps_the_page() {
        assert_eq!(in_language("/fr", Locale::en), "/en");
        assert_eq!(in_language("/en/", Locale::fr), "/fr");
        assert_eq!(
            in_language("/fr/projects/sk-website", Locale::en),
            "/en/projects/sk-website"
        );
        assert_eq!(in_language("/nowhere/", Locale::fr), "/fr/nowhere");
        assert_eq!(in_language("/", Locale::fr), "/fr");
    }

    #[test]
    fn a_filter_goes_in_the_query() {
        assert_eq!(projects_filtered(Locale::fr, None, None), "/fr/projects");
        assert_eq!(
            projects_filtered(Locale::en, Some("rust"), Some("personal")),
            "/en/projects?technology=rust&kind=personal"
        );
        assert_eq!(
            projects_filtered(Locale::fr, None, Some("client")),
            "/fr/projects?kind=client"
        );
    }

    #[test]
    fn a_list_of_writings_keeps_its_topic() {
        assert_eq!(
            filed_under(Page::Articles, Locale::fr, None),
            "/fr/articles"
        );
        assert_eq!(
            filed_under(Page::Workshops, Locale::en, Some("rust")),
            "/en/workshops?topic=rust"
        );
    }

    #[test]
    fn the_traffic_counts_public_pages_without_their_language() {
        assert_eq!(counted_page("/fr").as_deref(), Some("/"));
        assert_eq!(counted_page("/en/projects/").as_deref(), Some("/projects"));
        assert_eq!(
            counted_page("/fr/projects/sk-website").as_deref(),
            Some("/projects/sk-website")
        );
        assert_eq!(
            counted_page("/en/technologies/rust").as_deref(),
            Some("/technologies/rust")
        );
        assert_eq!(
            counted_page("/en/articles/bounded-contexts-as-crates").as_deref(),
            Some("/articles/bounded-contexts-as-crates")
        );

        assert_eq!(
            counted_page("/fr/workshops/un-serveur").as_deref(),
            Some("/workshops/un-serveur")
        );

        for private in [
            "/fr/admin",
            "/fr/admin/presentations/abc",
            "/en/presentation/abc",
            "/fr/client-space",
            "/fr/projects/a/b",
            "/fr/projects/Bad",
            "/nowhere",
            "/de/projects",
        ] {
            assert_eq!(counted_page(private), None, "{private}");
        }
    }
}
