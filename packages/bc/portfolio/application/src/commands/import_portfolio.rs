use std::collections::BTreeSet;
use std::sync::Arc;

use portfolio_domain::{CaseStudy, PortfolioRepository, Technology};
use sk_kernel::{CommandHandler, Visibility};

use crate::PortfolioError;

/// Imports technologies and case studies from content files: each replaces
/// the one with the same slug, so importing again updates without
/// duplicates. A case study may use a technology imported earlier.
#[derive(Debug, Clone)]
pub struct ImportPortfolio {
    pub technologies: Vec<Technology>,
    pub case_studies: Vec<CaseStudy>,
}

/// What an import changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportReport {
    pub technologies: usize,
    pub case_studies: usize,
    pub drafts: usize,
}

#[derive(Debug)]
pub struct ImportPortfolioHandler<R> {
    portfolio: Arc<R>,
}

impl<R> ImportPortfolioHandler<R> {
    pub fn new(portfolio: Arc<R>) -> Self {
        Self { portfolio }
    }
}

impl<R: PortfolioRepository> ImportPortfolioHandler<R> {
    /// Rejects the files before anything is written, so a bad file changes
    /// nothing.
    async fn check(&self, command: &ImportPortfolio) -> Result<(), PortfolioError> {
        let mut known = BTreeSet::new();
        for technology in &command.technologies {
            if !known.insert(technology.slug().clone()) {
                return Err(PortfolioError::DuplicateTechnology(
                    technology.slug().clone(),
                ));
            }
        }
        for technology in self.portfolio.technologies().await? {
            known.insert(technology.slug().clone());
        }
        let mut case_studies = BTreeSet::new();
        for case_study in &command.case_studies {
            if !case_studies.insert(case_study.slug()) {
                return Err(PortfolioError::DuplicateCaseStudy(
                    case_study.slug().clone(),
                ));
            }
            if let Some(unknown) = case_study
                .technologies()
                .iter()
                .find(|used| !known.contains(&used.technology))
            {
                return Err(PortfolioError::UnknownTechnology {
                    case_study: case_study.slug().clone(),
                    technology: unknown.technology.clone(),
                });
            }
        }
        Ok(())
    }
}

impl<R: PortfolioRepository> CommandHandler<ImportPortfolio> for ImportPortfolioHandler<R> {
    type Output = ImportReport;
    type Error = PortfolioError;

    async fn handle(&self, command: ImportPortfolio) -> Result<ImportReport, PortfolioError> {
        self.check(&command).await?;
        for technology in &command.technologies {
            self.portfolio.save_technology(technology).await?;
        }
        for case_study in &command.case_studies {
            self.portfolio.save_case_study(case_study).await?;
        }
        Ok(ImportReport {
            technologies: command.technologies.len(),
            case_studies: command.case_studies.len(),
            drafts: command
                .case_studies
                .iter()
                .filter(|case_study| case_study.visibility() == Visibility::Private)
                .count(),
        })
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::Visibility;

    use super::*;
    use crate::testing::{InMemoryPortfolio, case_study, technology};

    #[tokio::test]
    async fn importing_twice_updates_without_duplicates() {
        let portfolio = Arc::new(InMemoryPortfolio::default());
        let import = ImportPortfolioHandler::new(portfolio.clone());
        let command = ImportPortfolio {
            technologies: vec![technology("rust"), technology("leptos"), technology("sql")],
            case_studies: vec![case_study(
                "sk-website",
                &["rust", "leptos", "sql"],
                Visibility::Public,
            )],
        };

        import.handle(command.clone()).await.expect("first import");
        let report = import.handle(command).await.expect("second import");

        assert_eq!(
            report,
            ImportReport {
                technologies: 3,
                case_studies: 1,
                drafts: 0
            }
        );
        assert_eq!(portfolio.case_studies().await.expect("read").len(), 1);
        assert_eq!(portfolio.technologies().await.expect("read").len(), 3);
    }

    #[tokio::test]
    async fn a_case_study_may_use_a_technology_imported_before() {
        let portfolio = Arc::new(InMemoryPortfolio::default());
        let import = ImportPortfolioHandler::new(portfolio.clone());
        import
            .handle(ImportPortfolio {
                technologies: vec![technology("rust"), technology("leptos"), technology("sql")],
                case_studies: vec![],
            })
            .await
            .expect("technologies");

        let report = import
            .handle(ImportPortfolio {
                technologies: vec![],
                case_studies: vec![case_study(
                    "maduka",
                    &["rust", "leptos", "sql"],
                    Visibility::Private,
                )],
            })
            .await
            .expect("case study");

        assert_eq!(report.drafts, 1);
    }

    #[tokio::test]
    async fn an_unknown_technology_writes_nothing() {
        let portfolio = Arc::new(InMemoryPortfolio::default());
        let result = ImportPortfolioHandler::new(portfolio.clone())
            .handle(ImportPortfolio {
                technologies: vec![technology("rust"), technology("leptos")],
                case_studies: vec![case_study(
                    "sk-website",
                    &["rust", "leptos", "cobol"],
                    Visibility::Public,
                )],
            })
            .await;

        assert!(matches!(
            result,
            Err(PortfolioError::UnknownTechnology { .. })
        ));
        assert_eq!(portfolio.technologies().await.expect("read"), []);
    }
}
