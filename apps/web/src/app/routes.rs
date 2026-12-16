//! The route table: every page and its address in each language.
//!
//! An address is the language followed by the same English segments in every
//! language: `/fr/sign-in`, `/en/sign-in`. Components never write a path by
//! hand, they ask this table, so changing an address is a one-line change. The router in [`super::root`] declares the
//! same addresses; a test checks that both agree.

use crate::shared::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Home,
    SignIn,
    Account,
    AdminAvailability,
}

impl Page {
    pub(crate) const ALL: [Self; 4] = [
        Self::Home,
        Self::SignIn,
        Self::Account,
        Self::AdminAvailability,
    ];

    pub(crate) fn path(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Home, Lang::Fr) => "/fr",
            (Self::Home, Lang::En) => "/en",
            (Self::SignIn, Lang::Fr) => "/fr/sign-in",
            (Self::SignIn, Lang::En) => "/en/sign-in",
            (Self::Account, Lang::Fr) => "/fr/account",
            (Self::Account, Lang::En) => "/en/account",
            (Self::AdminAvailability, Lang::Fr) => "/fr/admin/availability",
            (Self::AdminAvailability, Lang::En) => "/en/admin/availability",
        }
    }

    /// Whether search engines may list the page: the public ones only, not
    /// signing in nor what lies behind it.
    #[cfg(any(test, feature = "ssr"))]
    pub(crate) fn is_public(self) -> bool {
        matches!(self, Self::Home)
    }

    /// The page and language an address leads to, if the table knows it.
    pub(crate) fn locate(path: &str) -> Option<(Self, Lang)> {
        let path = match path.trim_end_matches('/') {
            "" => "/",
            trimmed => trimmed,
        };
        Self::ALL
            .into_iter()
            .flat_map(|page| Lang::ALL.map(|lang| (page, lang)))
            .find(|(page, lang)| page.path(*lang) == path)
    }
}

/// The address of the page on screen in another language: the same page when
/// the table knows it, otherwise the same address under the other language.
pub(crate) fn translate_path(path: &str, to: Lang) -> String {
    if let Some((page, _)) = Page::locate(path) {
        return page.path(to).to_owned();
    }
    let rest = Lang::from_path(path).map_or(path, |from| &path[1 + from.code().len()..]);
    format!("/{}{}", to.code(), rest.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_differ_only_by_their_language() {
        for page in Page::ALL {
            let segments = |lang: Lang| page.path(lang)[1 + lang.code().len()..].to_owned();
            assert_eq!(segments(Lang::Fr), segments(Lang::En), "{page:?}");
        }
    }

    #[test]
    fn every_page_is_found_at_its_own_address() {
        for page in Page::ALL {
            for lang in Lang::ALL {
                assert_eq!(Page::locate(page.path(lang)), Some((page, lang)));
            }
        }
    }

    #[test]
    fn every_address_starts_with_its_language() {
        for page in Page::ALL {
            for lang in Lang::ALL {
                assert_eq!(Lang::from_path(page.path(lang)), Some(lang), "{page:?}");
            }
        }
    }

    #[test]
    fn only_public_pages_are_indexed() {
        let public: Vec<Page> = Page::ALL
            .into_iter()
            .filter(|page| page.is_public())
            .collect();
        assert_eq!(public, [Page::Home]);
    }

    #[test]
    fn locate_ignores_a_trailing_slash() {
        assert_eq!(Page::locate("/fr/"), Some((Page::Home, Lang::Fr)));
        assert_eq!(Page::locate("/"), None);
        assert_eq!(Page::locate("/de"), None);
    }

    #[test]
    fn translate_path_keeps_the_page() {
        assert_eq!(translate_path("/fr", Lang::En), "/en");
        assert_eq!(translate_path("/en/", Lang::Fr), "/fr");
    }

    #[test]
    fn translate_path_moves_an_unknown_address_to_the_other_language() {
        assert_eq!(translate_path("/fr/nowhere", Lang::En), "/en/nowhere");
        assert_eq!(translate_path("/nowhere/", Lang::Fr), "/fr/nowhere");
        assert_eq!(translate_path("/", Lang::Fr), "/fr");
    }
}
