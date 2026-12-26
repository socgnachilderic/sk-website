use std::collections::BTreeMap;
use std::sync::Arc;

use site_domain::{Network, NotablePost, NotablePostRepository, PostText};
use sk_kernel::{
    Actor, AuditNote, Audited, CommandHandler, Grant, Language, Slug, Subject, YearMonth,
};

use super::order::{Towards, free_slug, shift};
use crate::SiteError;

/// Writes a publication put forward on the home page: a new one, put first,
/// without `slug`, else the one at `slug`.
#[derive(Debug, Clone)]
pub struct SavePost {
    pub actor: Actor,
    pub slug: Option<Slug>,
    pub network: Network,
    pub url: String,
    pub published: YearMonth,
    pub texts: BTreeMap<Language, PostText>,
}

impl SavePost {
    fn title(&self) -> &str {
        self.texts.values().next().map_or("", PostText::title)
    }
}

impl Audited<Slug> for SavePost {
    fn audit(&self) -> AuditNote {
        let id = self.slug.as_ref().map_or("", Slug::as_str);

        let action = if self.slug.is_some() {
            "written"
        } else {
            "created"
        };

        AuditNote::new(&self.actor, action, Subject::new("post", id)).labelled(self.title())
    }

    fn complete(note: &mut AuditNote, slug: &Slug) {
        note.subject.id = slug.to_string();
    }
}

/// Stops putting a publication forward.
#[derive(Debug, Clone)]
pub struct RemovePost {
    pub actor: Actor,
    pub slug: Slug,
}

impl Audited<()> for RemovePost {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "removed", Subject::new("post", &self.slug))
            .labelled(self.slug.to_string())
    }
}

/// Moves a publication by one place.
#[derive(Debug, Clone)]
pub struct MovePost {
    pub actor: Actor,
    pub slug: Slug,
    pub towards: Towards,
}

impl Audited<()> for MovePost {
    fn audit(&self) -> AuditNote {
        AuditNote::new(&self.actor, "moved", Subject::new("post", &self.slug))
            .labelled(self.slug.to_string())
    }
}

/// The owner's hand on the publications of the home page.
#[derive(Debug)]
pub struct PostCommandHandler<P> {
    posts: Arc<P>,
}

impl<P> PostCommandHandler<P> {
    pub fn new(posts: Arc<P>) -> Self {
        Self { posts }
    }
}

impl<P: NotablePostRepository> CommandHandler<SavePost> for PostCommandHandler<P> {
    type Output = Slug;
    type Error = SiteError;

    async fn handle(&self, command: SavePost) -> Result<Slug, SiteError> {
        command.actor.require(Grant::Owner)?;
        let mut posts = self.posts.posts().await?;
        let title = command.title().to_owned();

        let place = match &command.slug {
            Some(slug) => Some(
                posts
                    .iter()
                    .position(|post| post.slug() == slug)
                    .ok_or_else(|| SiteError::Unknown(slug.to_string()))?,
            ),
            None => None,
        };

        let slug = match command.slug {
            Some(slug) => slug,
            None => free_slug(&title, |slug| posts.iter().any(|post| post.slug() == slug))?,
        };

        let post = NotablePost::new(
            slug.clone(),
            command.network,
            &command.url,
            command.published,
            command.texts,
        )?;

        match place {
            Some(place) => posts[place] = post,
            None => posts.insert(0, post),
        }

        self.posts.replace_posts(&posts).await?;
        Ok(slug)
    }
}

impl<P: NotablePostRepository> CommandHandler<RemovePost> for PostCommandHandler<P> {
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: RemovePost) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        let mut posts = self.posts.posts().await?;
        let before = posts.len();
        posts.retain(|post| *post.slug() != command.slug);

        if posts.len() == before {
            return Err(SiteError::Unknown(command.slug.to_string()));
        }

        self.posts.replace_posts(&posts).await?;
        Ok(())
    }
}

impl<P: NotablePostRepository> CommandHandler<MovePost> for PostCommandHandler<P> {
    type Output = ();
    type Error = SiteError;

    async fn handle(&self, command: MovePost) -> Result<(), SiteError> {
        command.actor.require(Grant::Owner)?;
        let mut posts = self.posts.posts().await?;
        shift(
            &mut posts,
            &command.slug,
            NotablePost::slug,
            command.towards,
        )?;
        self.posts.replace_posts(&posts).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryPosts, owner, post};

    fn written(actor: Actor, slug: Option<&str>, url: &str) -> SavePost {
        SavePost {
            actor,
            slug: slug.map(|slug| slug.parse().expect("a slug")),
            network: Network::GitHub,
            url: url.to_owned(),
            published: "2026-12".parse().expect("a month"),
            texts: post("any").texts().clone(),
        }
    }

    #[tokio::test]
    async fn posts_are_added_first_rewritten_in_place_and_removed() {
        let posts = Arc::new(InMemoryPosts::default());
        posts
            .replace_posts(&[post("a"), post("b")])
            .await
            .expect("saved");
        let handler = PostCommandHandler::new(posts.clone());
        let link = "https://github.com/example";

        let added = handler
            .handle(written(owner(), None, link))
            .await
            .expect("added");
        handler
            .handle(written(owner(), Some("b"), link))
            .await
            .expect("rewritten");
        handler
            .handle(RemovePost {
                actor: owner(),
                slug: "a".parse().expect("a slug"),
            })
            .await
            .expect("removed");

        let left = posts.posts().await.expect("read");
        assert_eq!(left.len(), 2);
        assert_eq!(left[0].slug(), &added);
        assert_eq!(left[1].network(), Network::GitHub);
    }

    #[tokio::test]
    async fn a_visitor_or_an_unsafe_link_changes_nothing() {
        let posts = Arc::new(InMemoryPosts::default());
        let handler = PostCommandHandler::new(posts.clone());

        let visitor = handler
            .handle(written(Actor::Visitor, None, "https://github.com"))
            .await;
        let unsafe_link = handler
            .handle(written(owner(), None, "javascript:alert(1)"))
            .await;

        assert!(matches!(visitor, Err(SiteError::Denied(_))));
        assert!(matches!(unsafe_link, Err(SiteError::Invalid(_))));
        assert_eq!(posts.posts().await.expect("read"), []);
    }
}
