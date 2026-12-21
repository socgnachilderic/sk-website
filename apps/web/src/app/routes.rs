//! The route table: every page and its address in each language.
//!
//! An address is the language followed by the same English segments in every
//! language: `/fr/sign-in`, `/en/sign-in`. Components never write a path by
//! hand, they ask this table, so changing an address is a one-line change. The router in [`super::root`] declares the
//! same addresses; a test checks that both agree.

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
    /// How the owner leads a project, from the need to production.
    Method,
    /// The reading notebook: books and the passage kept from each.
    Reading,
    /// Who publishes the site, who hosts it, and the rights on its work.
    Legal,
    /// What the site keeps about its visitors, and for how long.
    Privacy,
    /// `/admin`, the way in: it leads to the account, or to signing in.
    Admin,
    SignIn,
    SetUp,
    Account,
    AdminAvailability,
    /// The presentations the owner prepares for applications.
    AdminPresentations,
    /// The owner's articles, drafts included.
    AdminArticles,
    /// The topics articles are filed under.
    AdminTopics,
    AdminInvitations,
    /// The case studies, whose text the owner rewrites.
    AdminCaseStudies,
    /// The journal of the owner's changes.
    AdminJournal,
}

impl Page {
    pub(crate) const ALL: [Self; 19] = [
        Self::Home,
        Self::Projects,
        Self::Resume,
        Self::Articles,
        Self::Method,
        Self::Reading,
        Self::Legal,
        Self::Privacy,
        Self::Admin,
        Self::SignIn,
        Self::SetUp,
        Self::Account,
        Self::AdminAvailability,
        Self::AdminPresentations,
        Self::AdminArticles,
        Self::AdminTopics,
        Self::AdminInvitations,
        Self::AdminCaseStudies,
        Self::AdminJournal,
    ];

    pub(crate) fn path(self, lang: Locale) -> &'static str {
        match (self, lang) {
            (Self::Home, Locale::fr) => "/fr",
            (Self::Home, Locale::en) => "/en",
            (Self::Projects, Locale::fr) => "/fr/projects",
            (Self::Projects, Locale::en) => "/en/projects",
            (Self::Resume, Locale::fr) => "/fr/resume",
            (Self::Resume, Locale::en) => "/en/resume",
            (Self::Articles, Locale::fr) => "/fr/articles",
            (Self::Articles, Locale::en) => "/en/articles",
            (Self::Method, Locale::fr) => "/fr/method",
            (Self::Method, Locale::en) => "/en/method",
            (Self::Reading, Locale::fr) => "/fr/reading",
            (Self::Reading, Locale::en) => "/en/reading",
            (Self::Legal, Locale::fr) => "/fr/legal",
            (Self::Legal, Locale::en) => "/en/legal",
            (Self::Privacy, Locale::fr) => "/fr/privacy",
            (Self::Privacy, Locale::en) => "/en/privacy",
            (Self::Admin, Locale::fr) => "/fr/admin",
            (Self::Admin, Locale::en) => "/en/admin",
            (Self::SignIn, Locale::fr) => "/fr/admin/auth/sign-in",
            (Self::SignIn, Locale::en) => "/en/admin/auth/sign-in",
            (Self::SetUp, Locale::fr) => "/fr/admin/auth/setup",
            (Self::SetUp, Locale::en) => "/en/admin/auth/setup",
            (Self::Account, Locale::fr) => "/fr/admin/account",
            (Self::Account, Locale::en) => "/en/admin/account",
            (Self::AdminAvailability, Locale::fr) => "/fr/admin/availability",
            (Self::AdminAvailability, Locale::en) => "/en/admin/availability",
            (Self::AdminPresentations, Locale::fr) => "/fr/admin/presentations",
            (Self::AdminPresentations, Locale::en) => "/en/admin/presentations",
            (Self::AdminArticles, Locale::fr) => "/fr/admin/articles",
            (Self::AdminArticles, Locale::en) => "/en/admin/articles",
            (Self::AdminTopics, Locale::fr) => "/fr/admin/topics",
            (Self::AdminTopics, Locale::en) => "/en/admin/topics",
            (Self::AdminInvitations, Locale::fr) => "/fr/admin/invitations",
            (Self::AdminInvitations, Locale::en) => "/en/admin/invitations",
            (Self::AdminCaseStudies, Locale::fr) => "/fr/admin/case-studies",
            (Self::AdminCaseStudies, Locale::en) => "/en/admin/case-studies",
            (Self::AdminJournal, Locale::fr) => "/fr/admin/journal",
            (Self::AdminJournal, Locale::en) => "/en/admin/journal",
        }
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
                | Self::Method
                | Self::Reading
                | Self::Legal
                | Self::Privacy
        )
    }

    /// The page and language an address leads to, if the table knows it.
    pub(crate) fn locate(path: &str) -> Option<(Self, Locale)> {
        let path = match path.trim_end_matches('/') {
            "" => "/",
            trimmed => trimmed,
        };
        Self::ALL
            .into_iter()
            .flat_map(|page| Locale::ALL.map(|lang| (page, lang)))
            .find(|(page, lang)| page.path(*lang) == path)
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
    AdminPresentation,
    /// An article in the editor, by its identifier.
    AdminArticle,
    /// The text of a case study in the editor.
    AdminCaseStudy,
    /// A presentation as it was sent, read by the recruiter invited to it.
    Presentation,
}

impl Detail {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 7] = [
        Self::CaseStudy,
        Self::Technology,
        Self::Article,
        Self::AdminPresentation,
        Self::AdminArticle,
        Self::AdminCaseStudy,
        Self::Presentation,
    ];

    /// The address with the slug as a parameter, as the router declares it.
    #[cfg(test)]
    pub(crate) fn pattern(self, lang: Locale) -> &'static str {
        match (self, lang) {
            (Self::CaseStudy, Locale::fr) => "/fr/projects/{slug}",
            (Self::CaseStudy, Locale::en) => "/en/projects/{slug}",
            (Self::Technology, Locale::fr) => "/fr/technologies/{slug}",
            (Self::Technology, Locale::en) => "/en/technologies/{slug}",
            (Self::Article, Locale::fr) => "/fr/articles/{slug}",
            (Self::Article, Locale::en) => "/en/articles/{slug}",
            (Self::AdminPresentation, Locale::fr) => "/fr/admin/presentations/{slug}",
            (Self::AdminPresentation, Locale::en) => "/en/admin/presentations/{slug}",
            (Self::AdminArticle, Locale::fr) => "/fr/admin/articles/{slug}",
            (Self::AdminArticle, Locale::en) => "/en/admin/articles/{slug}",
            (Self::AdminCaseStudy, Locale::fr) => "/fr/admin/case-studies/{slug}",
            (Self::AdminCaseStudy, Locale::en) => "/en/admin/case-studies/{slug}",
            (Self::Presentation, Locale::fr) => "/fr/presentation/{slug}",
            (Self::Presentation, Locale::en) => "/en/presentation/{slug}",
        }
    }

    pub(crate) fn path(self, lang: Locale, slug: &str) -> String {
        let section = match self {
            Self::CaseStudy => "projects",
            Self::Technology => "technologies",
            Self::Article => "articles",
            Self::AdminPresentation => "admin/presentations",
            Self::AdminArticle => "admin/articles",
            Self::AdminCaseStudy => "admin/case-studies",
            Self::Presentation => "presentation",
        };
        format!("/{}/{section}/{slug}", lang.code())
    }
}

/// The list of projects filtered by a technology, a kind, or both.
pub(crate) fn projects_filtered(
    lang: Locale,
    technology: Option<&str>,
    kind: Option<&str>,
) -> String {
    let mut path = Page::Projects.path(lang).to_owned();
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

/// The articles filed under a topic, or all of them.
pub(crate) fn articles_filtered(lang: Locale, topic: Option<&str>) -> String {
    match topic {
        Some(topic) => format!("{}?topic={topic}", Page::Articles.path(lang)),
        None => Page::Articles.path(lang).to_owned(),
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
    let lang = Locale::from_path(path)?;
    let rest = path[1 + lang.code().len()..].trim_end_matches('/');
    if let Some((page, _)) = Page::locate(path) {
        return page.is_public().then(|| {
            if rest.is_empty() {
                "/".to_owned()
            } else {
                rest.to_owned()
            }
        });
    }
    let (section, slug) = rest.strip_prefix('/')?.split_once('/')?;
    let slug_like = !slug.is_empty()
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    (matches!(section, "projects" | "technologies" | "articles") && slug_like)
        .then(|| rest.to_owned())
}

/// The address of the page on screen in another language: the same page when
/// the table knows it, otherwise the same address under the other language.
pub(crate) fn translate_path(path: &str, to: Locale) -> String {
    if let Some((page, _)) = Page::locate(path) {
        return page.path(to).to_owned();
    }
    let rest = Locale::from_path(path).map_or(path, |from| &path[1 + from.code().len()..]);
    format!("/{}{}", to.code(), rest.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_differ_only_by_their_language() {
        for page in Page::ALL {
            let segments = |lang: Locale| page.path(lang)[1 + lang.code().len()..].to_owned();
            assert_eq!(segments(Locale::fr), segments(Locale::en), "{page:?}");
        }
    }

    #[test]
    fn every_page_is_found_at_its_own_address() {
        for page in Page::ALL {
            for lang in Locale::ALL {
                assert_eq!(Page::locate(page.path(lang)), Some((page, lang)));
            }
        }
    }

    #[test]
    fn every_address_starts_with_its_language() {
        for page in Page::ALL {
            for lang in Locale::ALL {
                assert_eq!(Locale::from_path(page.path(lang)), Some(lang), "{page:?}");
            }
        }
    }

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
                Page::Method,
                Page::Reading,
                Page::Legal,
                Page::Privacy,
            ]
        );
    }

    #[test]
    fn a_detail_page_follows_its_pattern() {
        for detail in Detail::ALL {
            for lang in Locale::ALL {
                let pattern = detail.pattern(lang).replace("{slug}", "rust");
                assert_eq!(detail.path(lang, "rust"), pattern);
            }
        }
        assert_eq!(
            translate_path(
                &Detail::CaseStudy.path(Locale::fr, "sk-website"),
                Locale::en
            ),
            "/en/projects/sk-website"
        );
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
    fn locate_ignores_a_trailing_slash() {
        assert_eq!(Page::locate("/fr/"), Some((Page::Home, Locale::fr)));
        assert_eq!(Page::locate("/"), None);
        assert_eq!(Page::locate("/de"), None);
    }

    #[test]
    fn the_article_list_keeps_its_topic() {
        assert_eq!(articles_filtered(Locale::fr, None), "/fr/articles");
        assert_eq!(
            articles_filtered(Locale::en, Some("rust")),
            "/en/articles?topic=rust"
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
        for private in [
            "/fr/admin",
            "/fr/admin/presentations/abc",
            "/en/presentation/abc",
            "/fr/projects/a/b",
            "/fr/projects/Bad",
            "/nowhere",
            "/de/projects",
        ] {
            assert_eq!(counted_page(private), None, "{private}");
        }
    }

    #[test]
    fn translate_path_keeps_the_page() {
        assert_eq!(translate_path("/fr", Locale::en), "/en");
        assert_eq!(translate_path("/en/", Locale::fr), "/fr");
    }

    #[test]
    fn translate_path_moves_an_unknown_address_to_the_other_language() {
        assert_eq!(translate_path("/fr/nowhere", Locale::en), "/en/nowhere");
        assert_eq!(translate_path("/nowhere/", Locale::fr), "/fr/nowhere");
        assert_eq!(translate_path("/", Locale::fr), "/fr");
    }
}
