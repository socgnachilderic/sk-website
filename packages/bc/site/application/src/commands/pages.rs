use std::sync::Arc;

use site_domain::{CopyLine, CopySpot, PageName, PageRepository, PageText};
use sk_document::{Document, FigureCheck};
use sk_kernel::{Actor, AuditNote, Audited, CommandHandler, Grant, Language, Subject};

use crate::SiteError;

/// Rewrites lines of a page whose structure the code holds; a line without
/// a text goes back to the one written in the code.
#[derive(Debug, Clone)]
pub struct RewriteCopy {
    pub actor: Actor,
    /// The page, for the journal: `home`, `method`.
    pub page: String,
    pub lines: Vec<(CopySpot, Language, Option<String>)>,
}

impl Audited<()> for RewriteCopy {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "rewritten", Subject::new("page", &self.page))
            .labelled(self.page.clone())
    }
}

/// Writes one language of a page told as a document. A published page shows
/// it at once.
#[derive(Debug, Clone)]
pub struct WritePage {
    pub actor: Actor,
    pub name: PageName,
    pub language: Language,
    pub title: String,
    pub lede: Option<String>,
    pub body: Document,
}

impl Audited<()> for WritePage {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "written", Subject::new("page", &self.name)).labelled(format!(
            "{} ({})",
            self.title,
            self.language.code()
        ))
    }
}

/// Shows a page to everyone, or takes it off the site.
#[derive(Debug, Clone)]
pub struct PublishPage {
    pub actor: Actor,
    pub name: PageName,
    pub published: bool,
}

impl Audited<()> for PublishPage {
    fn audit(&self) -> AuditNote {
        let action = if self.published {
            "published"
        } else {
            "unpublished"
        };

        AuditNote::new(&self.actor, action, Subject::new("page", &self.name))
            .labelled(self.name.code())
    }
}

/// The owner's hand on the site's own pages.
#[derive(Debug)]
pub struct PageCommandHandler<P> {
    pages: Arc<P>,
    /// Whether readers can be given a text's formulas and figures.
    figures: Arc<dyn FigureCheck>,
}

impl<P> PageCommandHandler<P> {
    pub fn new(pages: Arc<P>, figures: Arc<dyn FigureCheck>) -> Self {
        Self { pages, figures }
    }
}

impl<P: PageRepository> CommandHandler<RewriteCopy> for PageCommandHandler<P> {
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: RewriteCopy) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        let mut lines = Vec::new();
        let mut reset = Vec::new();

        for (spot, language, text) in command.lines {
            match text {
                Some(text) => lines.push(CopyLine::new(spot, language, &text)?),
                None => reset.push((spot, language)),
            }
        }

        self.pages.save_copy(&lines, &reset).await?;
        Ok(())
    }
}

impl<P: PageRepository> CommandHandler<WritePage> for PageCommandHandler<P> {
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: WritePage) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        let text = PageText::new(&command.title, command.lede.as_deref(), command.body)?;
        let mut page = self.pages.page(command.name).await?;

        // A published page shows the text at once.
        if page.is_published() {
            self.figures.check(text.body())?;
        }

        page.write(command.language, text);
        self.pages.save_page(&page).await?;
        Ok(())
    }
}

impl<P: PageRepository> CommandHandler<PublishPage> for PageCommandHandler<P> {
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: PublishPage) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        let mut page = self.pages.page(command.name).await?;

        if command.published {
            for text in page.texts().values() {
                self.figures.check(text.body())?;
            }

            page.publish()?;
        } else {
            page.unpublish();
        }

        self.pages.save_page(&page).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use sk_kernel::QueryHandler;

    use super::*;
    use crate::queries::{GetCopy, GetPage, PageQueryHandler};
    use crate::testing::{InMemoryPages, owner, paragraph};

    fn spot(name: &str) -> CopySpot {
        name.parse().expect("a spot")
    }

    fn rewrite(actor: Actor, text: Option<&str>) -> RewriteCopy {
        RewriteCopy {
            actor,
            page: "home".to_owned(),
            lines: vec![(spot("home.lede"), Language::French, text.map(str::to_owned))],
        }
    }

    #[tokio::test]
    async fn a_line_is_rewritten_then_given_back_to_the_code() {
        let pages = Arc::new(InMemoryPages::default());
        let write = PageCommandHandler::new(pages.clone(), Arc::new(sk_document::Unchecked));
        let read = PageQueryHandler::new(pages);

        write
            .handle(rewrite(owner(), Some("Bonjour.")))
            .await
            .expect("rewritten");
        let copy = read.handle(GetCopy).await.expect("read");
        assert_eq!(copy.len(), 1);
        assert_eq!(copy[0].text, "Bonjour.");

        write.handle(rewrite(owner(), None)).await.expect("reset");
        assert_eq!(read.handle(GetCopy).await.expect("read"), []);
        assert!(matches!(
            write.handle(rewrite(Actor::Visitor, None)).await,
            Err(SiteError::Denied(_))
        ));
    }

    #[tokio::test]
    async fn a_page_is_read_once_published_in_every_language() {
        let pages = Arc::new(InMemoryPages::default());
        let write = PageCommandHandler::new(pages.clone(), Arc::new(sk_document::Unchecked));
        let read = PageQueryHandler::new(pages);
        let text = |language| WritePage {
            actor: owner(),
            name: PageName::About,
            language,
            title: "About".to_owned(),
            lede: None,
            body: paragraph("Hello."),
        };
        let publish = PublishPage {
            actor: owner(),
            name: PageName::About,
            published: true,
        };
        let get = GetPage {
            name: PageName::About,
            language: Language::English,
        };

        write
            .handle(text(Language::English))
            .await
            .expect("written");
        assert!(write.handle(publish.clone()).await.is_err());
        assert_eq!(read.handle(get).await.expect("read"), None);

        write.handle(text(Language::French)).await.expect("written");
        write.handle(publish).await.expect("published");
        let shown = read.handle(get).await.expect("read").expect("published");
        assert_eq!(shown.title, "About");
    }
}
