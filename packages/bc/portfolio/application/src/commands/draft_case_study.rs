use std::collections::BTreeMap;

use portfolio_domain::{
    CaseStudy, CaseStudyTranslation, Document, Figure, Period, PortfolioRepository, ProjectKind,
    Slug, Svg, UsedTechnology,
};
use sk_document::Mask;
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Language, Subject, Visibility};
use uuid::Uuid;

use super::PortfolioCommandHandler;
use crate::{ClientAgreements, PortfolioError};

/// A case study's words in one language, as the owner begins it.
#[derive(Debug, Clone)]
pub struct DraftText {
    pub title: String,
    pub tagline: String,
    pub role: String,
    pub visual_alt: String,
    /// What the figure measures.
    pub figure_label: String,
    pub body: Document,
}

/// Begins a case study from a client's project, once the client agreed: a
/// draft, for the owner to write in the block editor.
#[derive(Debug, Clone)]
pub struct DraftCaseStudy {
    pub actor: Actor,
    pub project: Uuid,
    pub slug: Slug,
    pub period: Period,
    pub team_size: u16,
    pub visual: Svg,
    /// The main ones.
    pub technologies: Vec<Slug>,
    pub figure: String,
    pub texts: BTreeMap<Language, DraftText>,
}

impl Audited<()> for DraftCaseStudy {
    fn audit(&self) -> AuditNote {
        AuditNote::new(
            &self.actor,
            "created",
            Subject::new("case_study", &self.slug),
        )
        .labelled(self.slug.to_string())
    }
}

impl<R, A> CommandHandler<DraftCaseStudy> for PortfolioCommandHandler<R, A>
where
    R: PortfolioRepository,
    A: ClientAgreements,
{
    type Output = ();
    type Error = PortfolioError;

    async fn handle(&self, command: DraftCaseStudy) -> Result<(), PortfolioError> {
        command.actor.require(Grant::Owner)?;
        let words = self
            .agreements
            .kept_private(command.project)
            .await?
            .ok_or(PortfolioError::NotAgreed)?;

        // The address is the one thing that cannot be masked.
        if Mask::new(words.iter().map(String::as_str)).hides(command.slug.as_str()) {
            return Err(PortfolioError::PrivateSlug(command.slug));
        }

        if self
            .portfolio
            .find_case_study(&command.slug)
            .await?
            .is_some()
        {
            return Err(PortfolioError::DuplicateCaseStudy(command.slug));
        }

        let known = self.portfolio.technologies().await?;

        if let Some(unknown) = command
            .technologies
            .iter()
            .find(|slug| !known.iter().any(|technology| technology.slug() == *slug))
        {
            return Err(PortfolioError::UnknownTechnology {
                case_study: command.slug,
                technology: unknown.clone(),
            });
        }

        let texts = command
            .texts
            .into_iter()
            .map(|(language, text)| {
                let figure = Figure::new(&command.figure, &text.figure_label)?;
                let told = CaseStudyTranslation::new(
                    &text.title,
                    &text.tagline,
                    &text.role,
                    &text.visual_alt,
                    vec![figure],
                    text.body,
                )?;
                Ok((language, told))
            })
            .collect::<Result<_, PortfolioError>>()?;
        let case_study = CaseStudy::new(
            command.slug,
            ProjectKind::Client,
            command.period,
            command.team_size,
            Visibility::Private,
            command.visual,
            command
                .technologies
                .into_iter()
                .map(|technology| UsedTechnology {
                    technology,
                    main: true,
                })
                .collect(),
            Vec::new(),
            texts,
        )?
        .drawn_from(command.project);
        self.portfolio.save_case_study(&case_study).await?;
        Ok(())
    }
}

/// Says who may read a case study: everyone, the recruiters, or the owner
/// alone.
#[derive(Debug, Clone)]
pub struct ShowCaseStudy {
    pub actor: Actor,
    pub slug: Slug,
    pub visibility: Visibility,
}

impl Audited<()> for ShowCaseStudy {
    fn audit(&self) -> AuditNote {
        let action = match self.visibility {
            Visibility::Public => "published",
            Visibility::Restricted => "restricted",
            Visibility::Private => "unpublished",
        };

        AuditNote::new(&self.actor, action, Subject::new("case_study", &self.slug))
            .labelled(self.slug.to_string())
    }
}

impl<R, A> CommandHandler<ShowCaseStudy> for PortfolioCommandHandler<R, A>
where
    R: PortfolioRepository,
    A: ClientAgreements,
{
    type Output = ();
    type Error = PortfolioError;

    async fn handle(&self, command: ShowCaseStudy) -> Result<(), PortfolioError> {
        command.actor.require(Grant::Owner)?;

        let Some(case_study) = self.portfolio.find_case_study(&command.slug).await? else {
            return Err(PortfolioError::UnknownCaseStudy(command.slug));
        };

        if let Some(project) = case_study.client_project()
            && command.visibility != Visibility::Private
            && self.agreements.kept_private(project).await?.is_none()
        {
            return Err(PortfolioError::NotAgreed);
        }

        self.portfolio
            .save_case_study(&case_study.shown_to(command.visibility))
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use portfolio_domain::Block;
    use sk_document::Unchecked;

    use super::*;
    use crate::testing::{Agreements, InMemoryPortfolio, owner, recruiter, with};

    fn draft(actor: Actor, slug: &str) -> DraftCaseStudy {
        let text = DraftText {
            title: "Stock, without surprises".to_owned(),
            tagline: "What is left, at any time.".to_owned(),
            role: "Architect".to_owned(),
            visual_alt: "A plan".to_owned(),
            figure_label: "stock-outs".to_owned(),
            body: Document::new(vec![Block::Heading {
                level: 2,
                text: "The need".to_owned(),
                visibility: Visibility::Public,
            }])
            .expect("a document"),
        };
        DraftCaseStudy {
            actor,
            project: Uuid::nil(),
            slug: slug.parse().expect("a slug"),
            period: Period::new("2026-01".parse().expect("a month"), None).expect("a period"),
            team_size: 1,
            visual: Svg::parse("<svg></svg>").expect("a drawing"),
            technologies: ["rust", "leptos", "sql"]
                .map(|slug| slug.parse().expect("a slug"))
                .to_vec(),
            figure: "0".to_owned(),
            texts: Language::ALL
                .into_iter()
                .map(|language| (language, text.clone()))
                .collect(),
        }
    }

    async fn writer(
        agreements: Agreements,
    ) -> (
        Arc<InMemoryPortfolio>,
        PortfolioCommandHandler<InMemoryPortfolio, Agreements>,
    ) {
        let portfolio = with(&[("other", &["rust", "leptos", "sql"], Visibility::Public)]).await;
        let handler = PortfolioCommandHandler::new(
            Arc::clone(&portfolio),
            Arc::new(Unchecked),
            Arc::new(agreements),
        );
        (portfolio, handler)
    }

    #[tokio::test]
    async fn a_client_s_project_is_drafted_once_they_agree() {
        let (_, refused) = writer(Agreements(None)).await;
        assert!(matches!(
            refused.handle(draft(owner(), "stock")).await,
            Err(PortfolioError::NotAgreed)
        ));

        let (portfolio, agreed) = writer(Agreements(Some(vec!["Acme Corp".to_owned()]))).await;
        assert!(matches!(
            agreed.handle(draft(recruiter(), "stock")).await,
            Err(PortfolioError::Denied(_))
        ));
        assert!(matches!(
            agreed.handle(draft(owner(), "acme-corp-stock")).await,
            Err(PortfolioError::PrivateSlug(_))
        ));
        assert!(matches!(
            agreed.handle(draft(owner(), "other")).await,
            Err(PortfolioError::DuplicateCaseStudy(_))
        ));
        agreed
            .handle(draft(owner(), "stock"))
            .await
            .expect("drafted");

        let kept = portfolio
            .find_case_study(&"stock".parse().expect("a slug"))
            .await
            .expect("read")
            .expect("found");
        assert_eq!(kept.visibility(), Visibility::Private);
        assert_eq!(kept.client_project(), Some(Uuid::nil()));
        assert_eq!(kept.kind(), ProjectKind::Client);
    }

    #[tokio::test]
    async fn it_is_published_only_while_they_agree() {
        let show = |slug: &str, visibility| ShowCaseStudy {
            actor: owner(),
            slug: slug.parse().expect("a slug"),
            visibility,
        };
        let (portfolio, agreed) = writer(Agreements(Some(Vec::new()))).await;
        agreed
            .handle(draft(owner(), "stock"))
            .await
            .expect("drafted");
        agreed
            .handle(show("stock", Visibility::Public))
            .await
            .expect("published");

        let changed = PortfolioCommandHandler::new(
            portfolio,
            Arc::new(Unchecked),
            Arc::new(Agreements(None)),
        );
        assert!(matches!(
            changed.handle(show("stock", Visibility::Restricted)).await,
            Err(PortfolioError::NotAgreed)
        ));
        changed
            .handle(show("stock", Visibility::Private))
            .await
            .expect("taken off");
        changed
            .handle(show("other", Visibility::Restricted))
            .await
            .expect("no client to ask");
    }
}
