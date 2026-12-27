use serde::{Deserialize, Serialize};
use sk_document::ContentKind;

use crate::app::routes::{Detail, Page};
use crate::i18n::Locale;

/// What a piece of writing is for: an article to read, or a workshop to do.
/// Each form has its list and its addresses; the rest is shared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Form {
    Article,
    Workshop,
}

impl Form {
    /// The public list.
    pub(crate) fn page(self) -> Page {
        match self {
            Self::Article => Page::Articles,
            Self::Workshop => Page::Workshops,
        }
    }

    /// Where readers find one of them.
    pub(crate) fn detail(self) -> Detail {
        match self {
            Self::Article => Detail::Article,
            Self::Workshop => Detail::Workshop,
        }
    }

    /// The file of one of them, beside its page.
    pub(crate) fn pdf(self, lang: Locale, slug: &str) -> String {
        format!("{}/pdf", self.detail().path(lang, slug))
    }

    /// The owner's list.
    pub(crate) fn desk(self) -> Page {
        match self {
            Self::Article => Page::AdminArticles,
            Self::Workshop => Page::AdminWorkshops,
        }
    }

    /// The folder its images are kept in.
    pub(crate) fn content(self) -> ContentKind {
        match self {
            Self::Article => ContentKind::Articles,
            Self::Workshop => ContentKind::Workshops,
        }
    }
}

#[cfg(feature = "ssr")]
mod from_context {
    use super::Form;

    impl From<blog_application::Form> for Form {
        fn from(form: blog_application::Form) -> Self {
            match form {
                blog_application::Form::Article => Self::Article,
                blog_application::Form::Workshop => Self::Workshop,
            }
        }
    }

    impl From<Form> for blog_application::Form {
        fn from(form: Form) -> Self {
            match form {
                Form::Article => Self::Article,
                Form::Workshop => Self::Workshop,
            }
        }
    }
}
