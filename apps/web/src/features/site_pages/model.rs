use serde::{Deserialize, Serialize};
use sk_document::Document;

use super::spots::Spot;
use crate::app::routes::Page;
use crate::features::document::BlockView;
use crate::i18n::{Locale, td_string};

/// A page the owner tells as a document. Readers find it once published.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum WrittenPage {
    About,
    Services,
}

impl WrittenPage {
    pub(crate) const ALL: [Self; 2] = [Self::About, Self::Services];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::About => "about",
            Self::Services => "services",
        }
    }

    /// Where readers find it.
    pub(crate) fn page(self) -> Page {
        match self {
            Self::About => Page::About,
            Self::Services => Page::Services,
        }
    }

    /// How links name it.
    pub(crate) fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::About => td_string!(locale, footer.about),
            Self::Services => td_string!(locale, footer.services),
        }
    }
}

/// A line of the copy as the owner rewrote it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct WrittenLine {
    pub(crate) spot: String,
    pub(crate) language: Locale,
    pub(crate) text: String,
}

/// What the owner made of the site's own pages: the lines rewritten, in
/// both languages, and the pages published.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SiteWords {
    pub(crate) lines: Vec<WrittenLine>,
    pub(crate) pages: Vec<WrittenPage>,
    /// Whether a client's testimonial is published.
    pub(crate) testimonials: bool,
}

impl SiteWords {
    /// What `spot` says in `locale`: the owner's words, else the site's.
    pub(crate) fn text(&self, spot: Spot, locale: Locale) -> String {
        self.lines
            .iter()
            .find(|line| line.spot == spot.key() && line.language == locale)
            .map_or_else(
                || spot.standard(locale).to_owned(),
                |line| line.text.clone(),
            )
    }
}

/// A published page, in the reader's language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct PageView {
    pub(crate) title: String,
    pub(crate) lede: Option<String>,
    pub(crate) blocks: Vec<BlockView>,
}

/// A page in the owner's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PageLineView {
    pub(crate) page: WrittenPage,
    pub(crate) published: bool,
    /// The languages it is written in.
    pub(crate) languages: Vec<Locale>,
}

impl PageLineView {
    /// Whether it may be published: it is told in every language.
    pub(crate) fn is_told(&self) -> bool {
        Locale::ALL
            .iter()
            .all(|language| self.languages.contains(language))
    }
}

/// One language of a page in the editor; blank until it is written.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct PageEditorView {
    pub(crate) line: PageLineView,
    pub(crate) title: String,
    pub(crate) lede: String,
    pub(crate) body: Document,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rewritten_line_replaces_the_sites_in_its_language_only() {
        let words = SiteWords {
            lines: vec![WrittenLine {
                spot: Spot::HomeLede.key().to_owned(),
                language: Locale::fr,
                text: "Bonjour.".to_owned(),
            }],
            pages: Vec::new(),
            testimonials: false,
        };

        assert_eq!(words.text(Spot::HomeLede, Locale::fr), "Bonjour.");
        assert_eq!(
            words.text(Spot::HomeLede, Locale::en),
            Spot::HomeLede.standard(Locale::en)
        );
    }
}
