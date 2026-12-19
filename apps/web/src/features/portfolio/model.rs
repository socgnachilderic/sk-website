use serde::{Deserialize, Serialize};

/// A technology, and where it leads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TechnologyLink {
    pub(crate) slug: String,
    pub(crate) name: String,
}

/// What a recruiter judges a project on in thirty seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CaseStudyCard {
    pub(crate) slug: String,
    /// `personal`, `client` or `employer`.
    pub(crate) kind: String,
    pub(crate) title: String,
    pub(crate) tagline: String,
    pub(crate) role: String,
    /// `YYYY-MM`.
    pub(crate) started: String,
    /// `YYYY-MM`, or `None` while it goes on.
    pub(crate) ended: Option<String>,
    pub(crate) team_size: u16,
    /// `public`, `restricted` (signed-in recruiters) or `private` (a draft):
    /// only those who may read it ever receive it.
    pub(crate) visibility: String,
    /// Value and what it measures.
    pub(crate) figures: Vec<(String, String)>,
    pub(crate) technologies: Vec<TechnologyLink>,
    /// SVG drawn by the owner, put as is in the page.
    pub(crate) visual: String,
    pub(crate) visual_alt: String,
}

impl CaseStudyCard {
    /// Whether everyone may read it, search engines included.
    pub(crate) fn is_public(&self) -> bool {
        self.visibility == "public"
    }
}

/// Text within a block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum InlineView {
    Text(String),
    Strong(Vec<InlineView>),
    Emphasis(Vec<InlineView>),
    Code(String),
    Link {
        href: String,
        children: Vec<InlineView>,
    },
}

/// A block of a case study, ready to show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum BlockView {
    Heading {
        level: u8,
        text: String,
        anchor: String,
        /// `restricted` or `private` when the section is kept from the
        /// public; only those it is meant for receive it.
        kept: Option<String>,
    },
    Paragraph(Vec<InlineView>),
    List {
        ordered: bool,
        items: Vec<Vec<InlineView>>,
    },
    /// Code coloured by the server: escaped HTML spans.
    Code {
        language: Option<String>,
        html: String,
    },
    /// An SVG drawing, put as is in the page.
    Figure {
        svg: String,
        alt: String,
        caption: Option<String>,
    },
    Quote(Vec<InlineView>),
}

/// A whole case study.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CaseStudyView {
    pub(crate) card: CaseStudyCard,
    /// Every technology, main ones first.
    pub(crate) technologies: Vec<TechnologyLink>,
    pub(crate) blocks: Vec<BlockView>,
}

/// A value to filter on, and how many projects have it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FacetView {
    pub(crate) slug: String,
    pub(crate) name: String,
    pub(crate) count: usize,
}

/// The projects matching a filter, and what the filter offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CaseStudiesView {
    pub(crate) case_studies: Vec<CaseStudyCard>,
    pub(crate) technologies: Vec<FacetView>,
    pub(crate) kinds: Vec<FacetView>,
}

/// A technology and the projects that use it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TechnologyView {
    pub(crate) technology: TechnologyLink,
    pub(crate) case_studies: Vec<CaseStudyCard>,
    /// The slug of the résumé's skill for this technology, if it has one.
    pub(crate) skill: Option<String>,
}

/// An anchor for a heading: its words, lowercase, joined by hyphens.
#[cfg(any(test, feature = "ssr"))]
fn anchor(text: &str) -> String {
    let mut anchor = String::new();
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
    {
        if !anchor.is_empty() {
            anchor.push('-');
        }
        anchor.extend(word.chars().flat_map(char::to_lowercase));
    }
    anchor
}

#[cfg(feature = "ssr")]
mod from_dto {
    use portfolio_application::{
        CaseStudyDto, CaseStudyList, CaseStudySummary, FacetDto, TechnologyDto, TechnologyPage,
    };
    use portfolio_domain::{Block, Inline};

    use super::{
        BlockView, CaseStudiesView, CaseStudyCard, CaseStudyView, FacetView, InlineView,
        TechnologyLink, TechnologyView, anchor,
    };
    use crate::server::highlight::highlight;

    impl From<TechnologyDto> for TechnologyLink {
        fn from(dto: TechnologyDto) -> Self {
            Self {
                slug: dto.slug,
                name: dto.name,
            }
        }
    }

    impl From<FacetDto> for FacetView {
        fn from(dto: FacetDto) -> Self {
            Self {
                slug: dto.slug,
                name: dto.name,
                count: dto.count,
            }
        }
    }

    impl From<CaseStudySummary> for CaseStudyCard {
        fn from(dto: CaseStudySummary) -> Self {
            Self {
                slug: dto.slug,
                kind: dto.kind,
                title: dto.title,
                tagline: dto.tagline,
                role: dto.role,
                started: dto.started,
                ended: dto.ended,
                team_size: dto.team_size,
                visibility: dto.visibility.code().to_owned(),
                figures: dto
                    .figures
                    .into_iter()
                    .map(|figure| (figure.value, figure.label))
                    .collect(),
                technologies: dto
                    .main_technologies
                    .into_iter()
                    .map(TechnologyLink::from)
                    .collect(),
                visual: dto.visual,
                visual_alt: dto.visual_alt,
            }
        }
    }

    fn inlines(inlines: &[Inline]) -> Vec<InlineView> {
        inlines
            .iter()
            .map(|inline| match inline {
                Inline::Text { text } => InlineView::Text(text.clone()),
                Inline::Strong { children } => InlineView::Strong(self::inlines(children)),
                Inline::Emphasis { children } => InlineView::Emphasis(self::inlines(children)),
                Inline::Code { text } => InlineView::Code(text.clone()),
                Inline::Link { href, children } => InlineView::Link {
                    href: href.clone(),
                    children: self::inlines(children),
                },
            })
            .collect()
    }

    impl From<CaseStudyDto> for CaseStudyView {
        fn from(dto: CaseStudyDto) -> Self {
            let blocks = dto
                .body
                .blocks()
                .iter()
                .filter_map(|block| {
                    Some(match block {
                        Block::Heading {
                            level,
                            text,
                            visibility,
                        } => BlockView::Heading {
                            level: *level,
                            text: text.clone(),
                            anchor: anchor(text),
                            kept: (!visibility.is_public()).then(|| visibility.code().to_owned()),
                        },
                        Block::Paragraph { children } => BlockView::Paragraph(inlines(children)),
                        Block::List { ordered, items } => BlockView::List {
                            ordered: *ordered,
                            items: items.iter().map(|item| inlines(item)).collect(),
                        },
                        Block::Code { language, source } => BlockView::Code {
                            language: language.clone(),
                            html: highlight(language.as_deref(), source),
                        },
                        Block::Figure {
                            diagram,
                            alt,
                            caption,
                        } => BlockView::Figure {
                            svg: dto.diagrams.get(diagram)?.clone(),
                            alt: alt.clone(),
                            caption: caption.clone(),
                        },
                        Block::Quote { children } => BlockView::Quote(inlines(children)),
                    })
                })
                .collect();
            Self {
                card: dto.summary.into(),
                technologies: dto
                    .technologies
                    .into_iter()
                    .map(TechnologyLink::from)
                    .collect(),
                blocks,
            }
        }
    }

    impl From<CaseStudyList> for CaseStudiesView {
        fn from(dto: CaseStudyList) -> Self {
            Self {
                case_studies: dto
                    .case_studies
                    .into_iter()
                    .map(CaseStudyCard::from)
                    .collect(),
                technologies: dto.technologies.into_iter().map(FacetView::from).collect(),
                kinds: dto.kinds.into_iter().map(FacetView::from).collect(),
            }
        }
    }

    impl From<TechnologyPage> for TechnologyView {
        fn from(dto: TechnologyPage) -> Self {
            Self {
                technology: dto.technology.into(),
                case_studies: dto
                    .case_studies
                    .into_iter()
                    .map(CaseStudyCard::from)
                    .collect(),
                skill: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_anchor_keeps_the_words_only() {
        assert_eq!(
            anchor("Décisions et alternatives"),
            "décisions-et-alternatives"
        );
        assert_eq!(anchor("  Why  Rust? "), "why-rust");
    }
}
