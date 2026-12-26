#![allow(
    clippy::unused_async_trait_impl,
    reason = "`#[server]` generates a browser-side stub with nothing to await"
)]

//! A block drawn for the editor while its source is written: exactly what
//! the published page would show, or what is wrong with it.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use sk_document::Block;

use super::BlockView;
use crate::i18n::Locale;
use crate::shared::error::AppError;

/// What a block's source gives.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Preview {
    /// The block as readers would get it, if it can be drawn.
    pub(crate) view: Option<BlockView>,
    pub(crate) problem: Option<Problem>,
}

/// Why a block cannot be published as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Problem {
    /// What the server says of the source.
    Broken(String),
    /// A figure too heavy for a page, in kilobytes.
    Heavy(usize),
}

/// Draws `block` as the published page would. The owner's alone: drawing
/// takes the server's time.
#[server(input = leptos::server_fn::codec::Json)]
pub(crate) async fn draw_block(block: Block, language: Locale) -> Result<Preview, AppError> {
    use sk_document::{ContentKind, Document, FigureCheck, FigureProblem};
    use sk_kernel::Grant;

    use super::{name_technologies, shown_blocks};
    use crate::server::figures::SiteFigures;
    use crate::server::session::{actor, app_state};

    let actor = actor().await?;
    actor
        .require(Grant::Owner)
        .map_err(|_| AppError::forbidden())?;
    let document = Document::new(vec![block]).map_err(|error| AppError::rule(&error))?;

    // Typst works for a while: away from the threads that answer readers.
    let (problem, mut blocks) = tokio::task::spawn_blocking(move || {
        let problem = SiteFigures.check(&document).err();

        let blocks = if matches!(problem, Some(FigureProblem::Broken(_))) {
            Vec::new()
        } else {
            shown_blocks(&document, ContentKind::Articles, |_| None)
        };

        (problem, blocks)
    })
    .await
    .map_err(|error| AppError::failed(&error, "draw a block"))?;

    name_technologies(&mut blocks, &app_state()?, &actor, language).await;
    Ok(Preview {
        view: blocks.pop(),
        problem: problem.map(|problem| match problem {
            FigureProblem::Broken(why) => Problem::Broken(why),
            FigureProblem::TooHeavy { weight } => Problem::Heavy(weight / 1000),
        }),
    })
}

/// Every technology a block can point at: its slug and its name.
#[server]
pub(crate) async fn list_technologies() -> Result<Vec<(String, String)>, AppError> {
    use portfolio_application::PortfolioError;
    use portfolio_application::queries::OwnerTechnologies;
    use sk_kernel::QueryHandler;

    use crate::server::session::{actor, app_state};

    let technologies = app_state()?
        .portfolio_desk
        .handle(OwnerTechnologies {
            actor: actor().await?,
        })
        .await
        .map_err(|error| match error {
            PortfolioError::Denied(_) => AppError::forbidden(),
            error => AppError::failed(&error, "list the technologies"),
        })?;
    Ok(technologies
        .into_iter()
        .map(|technology| (technology.slug, technology.name))
        .collect())
}
