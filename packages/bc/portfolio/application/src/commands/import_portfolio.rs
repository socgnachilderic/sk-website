use std::collections::BTreeSet;
use std::sync::Arc;

use portfolio_domain::{CaseStudy, PortfolioRepository, Slug, Technology};
use sk_kernel::{CommandHandler, Language, Visibility};

use crate::PortfolioError;

/// Imports technologies and case studies from content files: each replaces
/// the one with the same slug, so importing again updates without
/// duplicates. A case study may use a technology imported earlier. A text
/// rewritten in the workshop is kept, unless `replace_rewritten`.
#[derive(Debug, Clone)]
pub struct ImportPortfolio {
    pub technologies: Vec<Technology>,
    pub case_studies: Vec<CaseStudy>,
    pub replace_rewritten: bool,
}

/// What an import changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub technologies: usize,
    pub case_studies: usize,
    pub drafts: usize,
    /// The texts rewritten in the workshop the import left alone.
    pub kept: Vec<(Slug, Language)>,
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

        let mut kept = Vec::new();

        for case_study in &command.case_studies {
            let mut case_study = case_study.clone();

            if !command.replace_rewritten
                && let Some(previous) = self.portfolio.find_case_study(case_study.slug()).await?
            {
                for language in case_study.keep_rewritten(&previous) {
                    kept.push((case_study.slug().clone(), language));
                }
            }

            self.portfolio.save_case_study(&case_study).await?;
        }

        Ok(ImportReport {
            technologies: command.technologies.len(),
            case_studies: command.case_studies.len(),
            drafts: command
                .case_studies
                .iter()
                .filter(|case_study| case_study.visibility() == Visibility::Private)
                .count(),
            kept,
        })
    }
}

#[cfg(test)]
mod tests {
    use portfolio_domain::{Block, Document, Inline};
    use sk_kernel::Visibility;

    use super::*;
    use crate::commands::{PortfolioCommandHandler, RewriteCaseStudy};
    use crate::testing::{InMemoryPortfolio, case_study, owner, technology};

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
            replace_rewritten: false,
        };

        import.handle(command.clone()).await.expect("first import");
        let report = import.handle(command).await.expect("second import");

        assert_eq!(
            report,
            ImportReport {
                technologies: 3,
                case_studies: 1,
                drafts: 0,
                kept: Vec::new(),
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
                replace_rewritten: false,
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
                replace_rewritten: false,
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
                replace_rewritten: false,
            })
            .await;

        assert!(matches!(
            result,
            Err(PortfolioError::UnknownTechnology { .. })
        ));
        assert_eq!(portfolio.technologies().await.expect("read"), []);
    }

    #[tokio::test]
    async fn a_text_rewritten_in_the_workshop_outlives_an_import_unless_replaced() {
        let portfolio = Arc::new(InMemoryPortfolio::default());
        let import = ImportPortfolioHandler::new(portfolio.clone());
        let files = |replace_rewritten| ImportPortfolio {
            technologies: vec![technology("rust"), technology("leptos"), technology("sql")],
            case_studies: vec![case_study(
                "booking",
                &["rust", "leptos", "sql"],
                Visibility::Public,
            )],
            replace_rewritten,
        };
        import.handle(files(false)).await.expect("first import");
        let rewritten = vec![Block::Paragraph {
            children: vec![Inline::Text {
                text: "Told again".to_owned(),
            }],
        }];
        PortfolioCommandHandler::new(
            portfolio.clone(),
            Arc::new(sk_document::Unchecked),
            Arc::new(crate::testing::Agreements(None)),
        )
        .handle(RewriteCaseStudy {
            actor: owner(),
            slug: "booking".parse().expect("a slug"),
            language: Language::English,
            body: Document::new(rewritten.clone()).expect("a document"),
        })
        .await
        .expect("rewritten");
        let english = |case_study: &CaseStudy| {
            let text = case_study.translation(Language::English);
            (text.body().blocks().to_vec(), text.rewritten())
        };
        let slug: Slug = "booking".parse().expect("a slug");

        let report = import.handle(files(false)).await.expect("second import");
        let kept = portfolio
            .find_case_study(&slug)
            .await
            .expect("read")
            .expect("found");
        assert_eq!(report.kept, [(slug.clone(), Language::English)]);
        assert_eq!(english(&kept), (rewritten, true));
        assert!(!kept.translation(Language::French).rewritten());

        let report = import.handle(files(true)).await.expect("forced import");
        let replaced = portfolio
            .find_case_study(&slug)
            .await
            .expect("read")
            .expect("found");
        assert_eq!(report.kept, []);
        assert!(!english(&replaced).1);
        assert_ne!(english(&replaced).0, english(&kept).0);
    }
}
