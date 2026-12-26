use std::sync::Arc;

use site_domain::{PageName, PageRepository};
use sk_kernel::{Actor, Grant, Language, QueryHandler};

use crate::SiteError;
use crate::dto::{CopyLineDto, OwnerPageDto, PageDto};

/// The lines the owner rewrote, in every language: the pages take the
/// others from the code.
#[derive(Debug, Clone, Copy)]
pub struct GetCopy;

/// A page told as a document, once published.
#[derive(Debug, Clone, Copy)]
pub struct GetPage {
    pub name: PageName,
    pub language: Language,
}

/// The names of the pages shown to everyone.
#[derive(Debug, Clone, Copy)]
pub struct PublishedPages;

/// Every page told as a document, published or not; the owner's alone.
#[derive(Debug, Clone)]
pub struct OwnerPages {
    pub actor: Actor,
}

/// Reads what the owner wrote of the site's own pages.
#[derive(Debug)]
pub struct PageQueryHandler<P> {
    pages: Arc<P>,
}

impl<P> PageQueryHandler<P> {
    pub fn new(pages: Arc<P>) -> Self {
        Self { pages }
    }
}

impl<P: PageRepository> QueryHandler<GetCopy> for PageQueryHandler<P> {
    type Output = Vec<CopyLineDto>;
    type Error = SiteError;

    async fn handle(&self, _query: GetCopy) -> Result<Vec<CopyLineDto>, SiteError> {
        let lines = self.pages.copy().await?;
        Ok(lines.iter().map(CopyLineDto::new).collect())
    }
}

impl<P: PageRepository> QueryHandler<GetPage> for PageQueryHandler<P> {
    type Output = Option<PageDto>;
    type Error = SiteError;

    async fn handle(&self, query: GetPage) -> Result<Option<PageDto>, SiteError> {
        let page = self.pages.page(query.name).await?;

        if !page.is_published() {
            return Ok(None);
        }

        Ok(page.text(query.language).map(PageDto::new))
    }
}

impl<P: PageRepository> QueryHandler<PublishedPages> for PageQueryHandler<P> {
    type Output = Vec<PageName>;
    type Error = SiteError;

    async fn handle(&self, _query: PublishedPages) -> Result<Vec<PageName>, SiteError> {
        let mut published = Vec::new();

        for name in PageName::ALL {
            if self.pages.page(name).await?.is_published() {
                published.push(name);
            }
        }

        Ok(published)
    }
}

impl<P: PageRepository> QueryHandler<OwnerPages> for PageQueryHandler<P> {
    type Output = Vec<OwnerPageDto>;
    type Error = SiteError;

    async fn handle(&self, query: OwnerPages) -> Result<Vec<OwnerPageDto>, SiteError> {
        query.actor.require(Grant::Owner)?;
        let mut pages = Vec::new();

        for name in PageName::ALL {
            pages.push(OwnerPageDto::new(&self.pages.page(name).await?));
        }

        Ok(pages)
    }
}
