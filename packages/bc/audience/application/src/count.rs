use std::sync::Arc;

use audience_domain::{PagePath, PageView, Source, TrafficRepository, looks_like_robot};
use chrono::Utc;
use sk_kernel::{Actor, CommandHandler, Grant};

use crate::AudienceError;

/// A page of the public site was read. The web layer names the page only
/// when it is public; the referrer's host is classified, then forgotten.
#[derive(Debug, Clone)]
pub struct CountPageView {
    pub actor: Actor,
    /// The page's path without its language: `/projects/sk-website`.
    pub page: String,
    /// The reader moved from another page of the site.
    pub within_site: bool,
    pub referrer_host: Option<String>,
    /// The site's own host, to tell a page of the site from another site.
    pub own_host: String,
    pub user_agent: Option<String>,
}

/// What became of a page read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counted {
    Counted,
    /// A robot, the owner, or a path that names no page.
    Ignored,
}

#[derive(Debug)]
pub struct CountPageViewHandler<R> {
    traffic: Arc<R>,
}

impl<R> CountPageViewHandler<R> {
    pub fn new(traffic: Arc<R>) -> Self {
        Self { traffic }
    }
}

impl<R: TrafficRepository> CommandHandler<CountPageView> for CountPageViewHandler<R> {
    type Output = Counted;
    type Error = AudienceError;

    async fn handle(&self, command: CountPageView) -> Result<Counted, AudienceError> {
        if command.actor.holds(Grant::Owner) || looks_like_robot(command.user_agent.as_deref()) {
            return Ok(Counted::Ignored);
        }

        let Ok(page) = PagePath::parse(&command.page) else {
            return Ok(Counted::Ignored);
        };

        let source = Source::of(
            command.within_site,
            command.referrer_host.as_deref(),
            &command.own_host,
        );
        self.traffic
            .count(&PageView {
                page,
                source,
                at: Utc::now(),
            })
            .await?;
        Ok(Counted::Counted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryTraffic;

    const FIREFOX: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";

    fn view(actor: Actor, page: &str, agent: &str) -> CountPageView {
        CountPageView {
            actor,
            page: page.to_owned(),
            within_site: false,
            referrer_host: Some("www.linkedin.com".to_owned()),
            own_host: "childeric.dev".to_owned(),
            user_agent: Some(agent.to_owned()),
        }
    }

    #[tokio::test]
    async fn a_reader_s_page_adds_one_to_its_totals() {
        let traffic = Arc::new(InMemoryTraffic::default());
        let handler = CountPageViewHandler::new(traffic.clone());

        let counted = handler
            .handle(view(Actor::Visitor, "/projects", FIREFOX))
            .await
            .expect("counted");

        assert_eq!(counted, Counted::Counted);
        let views = traffic.views();
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].source, Source::Social);
        assert_eq!(views[0].page.as_str(), "/projects");
    }

    #[tokio::test]
    async fn robots_the_owner_and_strange_paths_are_not_counted() {
        let traffic = Arc::new(InMemoryTraffic::default());
        let handler = CountPageViewHandler::new(traffic.clone());
        let owner = Actor::Account {
            id: uuid::Uuid::new_v4(),
            grants: vec![Grant::Owner],
        };

        for command in [
            view(owner, "/projects", FIREFOX),
            view(Actor::Visitor, "/projects", "Googlebot/2.1"),
            view(Actor::Visitor, "/admin/../x", FIREFOX),
        ] {
            assert_eq!(
                handler.handle(command).await.expect("answered"),
                Counted::Ignored
            );
        }

        assert_eq!(traffic.views(), []);
    }
}
