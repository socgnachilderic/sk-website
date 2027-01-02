//! Test doubles shared by the use case tests.

#![allow(
    clippy::unused_async_trait_impl,
    reason = "the repository port is asynchronous; the in-memory double has nothing to await"
)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use portfolio_domain::{
    Block, CaseStudy, CaseStudyTranslation, Document, Figure, Period, PortfolioRepository,
    ProjectKind, Slug, Svg, Technology, UsedTechnology,
};
use sk_kernel::{Actor, Grant, Language, RepositoryError, Visibility};

/// A poisoned lock only means another test thread panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Debug, Default)]
pub(crate) struct InMemoryPortfolio {
    technologies: Mutex<Vec<Technology>>,
    case_studies: Mutex<Vec<CaseStudy>>,
}

impl PortfolioRepository for InMemoryPortfolio {
    async fn save_technology(&self, technology: &Technology) -> Result<(), RepositoryError> {
        let mut all = lock(&self.technologies);
        all.retain(|known| known.slug() != technology.slug());
        all.push(technology.clone());
        Ok(())
    }

    async fn technologies(&self) -> Result<Vec<Technology>, RepositoryError> {
        Ok(lock(&self.technologies).clone())
    }

    async fn save_case_study(&self, case_study: &CaseStudy) -> Result<(), RepositoryError> {
        let mut all = lock(&self.case_studies);
        all.retain(|known| known.slug() != case_study.slug());
        all.push(case_study.clone());
        Ok(())
    }

    async fn find_case_study(&self, slug: &Slug) -> Result<Option<CaseStudy>, RepositoryError> {
        Ok(lock(&self.case_studies)
            .iter()
            .find(|case_study| case_study.slug() == slug)
            .cloned())
    }

    async fn case_studies(&self) -> Result<Vec<CaseStudy>, RepositoryError> {
        Ok(lock(&self.case_studies).clone())
    }
}

/// What every client answers: the words they keep private, or no.
#[derive(Debug)]
pub(crate) struct Agreements(pub(crate) Option<Vec<String>>);

impl crate::ClientAgreements for Agreements {
    async fn kept_private(
        &self,
        _project: uuid::Uuid,
    ) -> Result<Option<Vec<String>>, RepositoryError> {
        Ok(self.0.clone())
    }
}

fn slug(value: &str) -> Slug {
    value.parse().expect("a slug")
}

/// A technology named after its slug, capitalised: `sql` is `Sql`.
pub(crate) fn technology(value: &str) -> Technology {
    let mut name = value.to_owned();

    if let Some(first) = name.get_mut(0..1) {
        first.make_ascii_uppercase();
    }

    Technology::new(slug(value), &name).expect("a technology")
}

/// A personal project that started in 2025, using `technologies` as its main
/// ones. Its texts hold a public section, then one kept for recruiters.
pub(crate) fn case_study(value: &str, technologies: &[&str], visibility: Visibility) -> CaseStudy {
    let translations = Language::ALL
        .into_iter()
        .map(|language| {
            let body = Document::new(vec![
                Block::Heading {
                    level: 2,
                    text: "Context".to_owned(),
                    visibility: Visibility::Public,
                },
                Block::Heading {
                    level: 2,
                    text: "The client's code".to_owned(),
                    visibility: Visibility::Restricted,
                },
            ])
            .expect("a document");
            let text = CaseStudyTranslation::new(
                value,
                "A tagline",
                "Architect",
                "A drawing",
                vec![Figure::new("1", "release").expect("a figure")],
                body,
            )
            .expect("a text");
            (language, text)
        })
        .collect::<BTreeMap<_, _>>();
    CaseStudy::new(
        slug(value),
        ProjectKind::Personal,
        Period::new("2025-01".parse().expect("a month"), None).expect("a period"),
        1,
        visibility,
        Svg::parse("<svg></svg>").expect("a drawing"),
        technologies
            .iter()
            .map(|technology| UsedTechnology {
                technology: slug(technology),
                main: true,
            })
            .collect(),
        vec![],
        translations,
    )
    .expect("a case study")
}

/// A portfolio holding these case studies and every technology they use.
pub(crate) async fn with(case_studies: &[(&str, &[&str], Visibility)]) -> Arc<InMemoryPortfolio> {
    let portfolio = Arc::new(InMemoryPortfolio::default());

    for (value, technologies, visibility) in case_studies {
        for name in *technologies {
            portfolio
                .save_technology(&technology(name))
                .await
                .expect("saved");
        }

        portfolio
            .save_case_study(&case_study(value, technologies, *visibility))
            .await
            .expect("saved");
    }

    portfolio
}

pub(crate) fn recruiter() -> Actor {
    Actor::Account {
        id: uuid::Uuid::nil(),
        grants: vec![Grant::Recruiter],
    }
}

pub(crate) fn owner() -> Actor {
    Actor::Account {
        id: uuid::Uuid::nil(),
        grants: vec![Grant::Owner],
    }
}
