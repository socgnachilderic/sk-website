use std::sync::Arc;

use portfolio_domain::{Document, PortfolioRepository, Slug};
use sk_document::FigureCheck;
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Language, Subject};

use crate::{ClientAgreements, PortfolioError};

/// Replaces the text of a case study in one language, the owner's alone.
/// The rest (figures, technologies, drawings, visibility) stays as the
/// import left it, and the next import replaces the text again.
#[derive(Debug, Clone)]
pub struct RewriteCaseStudy {
    pub actor: Actor,
    pub slug: Slug,
    pub language: Language,
    pub body: Document,
}

impl Audited<()> for RewriteCaseStudy {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "rewritten",
            Subject::new("case_study", &self.slug),
        )
        .labelled(format!("{} ({})", self.slug, self.language.code()))
    }
}

#[derive(Debug)]
pub struct PortfolioCommandHandler<R, A> {
    pub(super) portfolio: Arc<R>,
    /// Whether readers can be given a text's formulas and figures.
    figures: Arc<dyn FigureCheck>,
    pub(super) agreements: Arc<A>,
}

impl<R, A> PortfolioCommandHandler<R, A> {
    pub fn new(portfolio: Arc<R>, figures: Arc<dyn FigureCheck>, agreements: Arc<A>) -> Self {
        Self {
            portfolio,
            figures,
            agreements,
        }
    }
}

impl<R, A> CommandHandler<RewriteCaseStudy> for PortfolioCommandHandler<R, A>
where
    R: PortfolioRepository,
    A: ClientAgreements,
{
    type Output = ();
    type Error = PortfolioError;

    async fn handle(&self, command: RewriteCaseStudy) -> Result<(), PortfolioError> {
        command.actor.require(Grant::Owner)?;

        let Some(mut case_study) = self.portfolio.find_case_study(&command.slug).await? else {
            return Err(PortfolioError::UnknownCaseStudy(command.slug));
        };

        // The text is live as soon as it is saved.
        self.figures.check(&command.body)?;
        case_study.rewrite(command.language, command.body)?;
        self.portfolio.save_case_study(&case_study).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use portfolio_domain::{Block, ValidationError};
    use sk_document::Unchecked;
    use sk_kernel::Visibility;

    use super::*;
    use crate::testing::{Agreements, owner, recruiter, with};

    fn rewrite(actor: Actor, slug: &str, blocks: Vec<Block>) -> RewriteCaseStudy {
        RewriteCaseStudy {
            actor,
            slug: slug.parse().expect("a slug"),
            language: Language::English,
            body: Document::new(blocks).expect("a document"),
        }
    }

    fn heading(text: &str) -> Block {
        Block::Heading {
            level: 2,
            text: text.to_owned(),
            visibility: Visibility::Public,
        }
    }

    #[tokio::test]
    async fn the_owner_rewrites_one_language_and_keeps_the_other() {
        let portfolio = with(&[("booking", &["rust", "leptos", "sql"], Visibility::Public)]).await;
        let handler = PortfolioCommandHandler::new(
            Arc::clone(&portfolio),
            Arc::new(Unchecked),
            Arc::new(Agreements(None)),
        );

        handler
            .handle(rewrite(owner(), "booking", vec![heading("Why")]))
            .await
            .expect("rewritten");

        let case_study = portfolio
            .find_case_study(&"booking".parse().expect("a slug"))
            .await
            .expect("read")
            .expect("found");
        assert_eq!(
            case_study.translation(Language::English).body().blocks(),
            [heading("Why")]
        );
        assert_eq!(
            case_study
                .translation(Language::French)
                .body()
                .blocks()
                .len(),
            2
        );
    }

    #[tokio::test]
    async fn nobody_else_rewrites_and_drawings_come_with_the_import() {
        let portfolio = with(&[("booking", &["rust", "leptos", "sql"], Visibility::Public)]).await;
        let handler = PortfolioCommandHandler::new(
            portfolio,
            Arc::new(Unchecked),
            Arc::new(Agreements(None)),
        );

        let recruiter = handler
            .handle(rewrite(recruiter(), "booking", vec![heading("Why")]))
            .await;
        let missing = handler
            .handle(rewrite(owner(), "nowhere", vec![heading("Why")]))
            .await;
        let drawing = handler
            .handle(rewrite(
                owner(),
                "booking",
                vec![Block::Figure {
                    diagram: "flow".to_owned(),
                    alt: "A flow".to_owned(),
                    caption: None,
                }],
            ))
            .await;

        assert!(matches!(recruiter, Err(PortfolioError::Denied(_))));
        assert!(matches!(missing, Err(PortfolioError::UnknownCaseStudy(_))));
        assert!(matches!(
            drawing,
            Err(PortfolioError::Invalid(
                ValidationError::UnknownDiagram { .. }
            ))
        ));
    }
}
