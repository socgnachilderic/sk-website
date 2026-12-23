use std::collections::BTreeSet;
use std::sync::Arc;

use site_domain::{NotablePost, NotablePostRepository};
use sk_kernel::CommandHandler;

use crate::SiteError;

/// Replaces the publications put forward on the home page.
#[derive(Debug, Clone)]
pub struct ImportPosts {
    /// In their order.
    pub posts: Vec<NotablePost>,
}

#[derive(Debug)]
pub struct ImportPostsHandler<R> {
    posts: Arc<R>,
}

impl<R> ImportPostsHandler<R> {
    pub fn new(posts: Arc<R>) -> Self {
        Self { posts }
    }
}

impl<R: NotablePostRepository> CommandHandler<ImportPosts> for ImportPostsHandler<R> {
    /// How many publications are now put forward.
    type Output = usize;
    type Error = SiteError;

    async fn handle(&self, command: ImportPosts) -> Result<usize, SiteError> {
        let mut slugs = BTreeSet::new();

        if let Some(twice) = command.posts.iter().find(|post| !slugs.insert(post.slug())) {
            return Err(SiteError::DuplicatePost(twice.slug().to_string()));
        }

        self.posts.replace_posts(&command.posts).await?;
        Ok(command.posts.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryPosts, post};

    #[tokio::test]
    async fn importing_replaces_the_posts() {
        let posts = Arc::new(InMemoryPosts::default());
        let import = ImportPostsHandler::new(posts.clone());

        import
            .handle(ImportPosts {
                posts: vec![post("a"), post("b")],
            })
            .await
            .expect("imported");
        import
            .handle(ImportPosts {
                posts: vec![post("b")],
            })
            .await
            .expect("imported again");

        assert_eq!(posts.posts().await.expect("read"), [post("b")]);
    }

    #[tokio::test]
    async fn a_post_twice_is_refused() {
        let result = ImportPostsHandler::new(Arc::new(InMemoryPosts::default()))
            .handle(ImportPosts {
                posts: vec![post("a"), post("a")],
            })
            .await;

        assert!(matches!(result, Err(SiteError::DuplicatePost(_))));
    }
}
