use serde::{Deserialize, Serialize};

use crate::features::document::BlockView;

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

#[cfg(feature = "ssr")]
mod from_dto {
    use super::{
        CaseStudiesView, CaseStudyCard, CaseStudyView, FacetView, TechnologyLink, TechnologyView,
    };
    use crate::features::document::shown_blocks;
    use portfolio_application::{
        CaseStudyDto, CaseStudyList, CaseStudySummary, FacetDto, TechnologyDto, TechnologyPage,
    };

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

    impl From<CaseStudyDto> for CaseStudyView {
        fn from(dto: CaseStudyDto) -> Self {
            let blocks = shown_blocks(&dto.body, sk_document::ContentKind::Projects, |name| {
                dto.diagrams.get(name).cloned()
            });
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
