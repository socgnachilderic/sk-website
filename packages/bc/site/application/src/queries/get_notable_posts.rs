use std::sync::Arc;

use site_domain::NotablePostRepository;
use sk_kernel::{Language, QueryHandler};

use crate::{PostDto, SiteError};

/// Reads the publications put forward on the home page, in their order.
#[derive(Debug, Clone, Copy)]
pub struct GetNotablePosts {
    pub language: Language,
}

#[derive(Debug)]
pub struct GetNotablePostsHandler<R> {
    posts: Arc<R>,
}

impl<R> GetNotablePostsHandler<R> {
    pub fn new(posts: Arc<R>) -> Self {
        Self { posts }
    }
}

impl<R: NotablePostRepository> QueryHandler<GetNotablePosts> for GetNotablePostsHandler<R> {
    type Output = Vec<PostDto>;
    type Error = SiteError;

    async fn handle(&self, query: GetNotablePosts) -> Result<Vec<PostDto>, SiteError> {
        Ok(self
            .posts
            .posts()
            .await?
            .iter()
            .map(|post| PostDto::new(post, query.language))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{InMemoryPosts, post};

    #[tokio::test]
    async fn posts_read_in_their_order() {
        let posts = Arc::new(InMemoryPosts::default());
        posts
            .replace_posts(&[post("b"), post("a")])
            .await
            .expect("saved");

        let read = GetNotablePostsHandler::new(posts)
            .handle(GetNotablePosts {
                language: Language::French,
            })
            .await
            .expect("read");

        let slugs: Vec<&str> = read.iter().map(|post| post.slug.as_str()).collect();
        assert_eq!(slugs, ["b", "a"]);
        assert_eq!(read[0].network, "linkedin");
        assert_eq!(read[0].published, "2026-11");
    }
}
