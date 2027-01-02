use blog_domain::{ArticleRepository, Form, Language, Slug, TopicRepository};
use sk_kernel::{Actor, QueryHandler};
use uuid::Uuid;

use super::{BlogQueryHandler, Shown};
use crate::BlogError;

/// What an article is called and where it is read: for what others keep
/// about it (its comments).
#[derive(Debug, Clone, Copy)]
pub struct NameWriting {
    pub id: Uuid,
    /// The reader's language; the other one names it when it is not told in
    /// this one.
    pub language: Language,
}

/// How an article stands for the public.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WritingName {
    /// No article goes by this identifier.
    Unknown,
    /// Nobody but the owner reads it now.
    Unpublished,
    Published {
        form: Form,
        language: Language,
        slug: Slug,
        title: String,
    },
}

impl<R: ArticleRepository + TopicRepository> QueryHandler<NameWriting> for BlogQueryHandler<R> {
    type Output = WritingName;
    type Error = BlogError;

    async fn handle(&self, query: NameWriting) -> Result<WritingName, BlogError> {
        let Some(article) = self.blog.find(query.id).await? else {
            return Ok(WritingName::Unknown);
        };

        let shown = Shown::in_language(&article, query.language, &Actor::Visitor)
            .filter(|_| article.is_on_site());
        Ok(match shown {
            None => WritingName::Unpublished,
            Some(shown) => WritingName::Published {
                form: article.form(),
                language: shown.version.language(),
                slug: shown.version.slug().clone(),
                title: shown.text.title().to_owned(),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::blog;

    #[tokio::test]
    async fn an_article_goes_by_the_name_the_public_reads() {
        let blog = blog().await;
        let articles = blog.all().await.expect("articles");
        let handler = BlogQueryHandler::new(blog);
        let name = |id| {
            handler.handle(NameWriting {
                id,
                language: Language::English,
            })
        };

        assert_eq!(
            name(Uuid::from_u128(404)).await.expect("an answer"),
            WritingName::Unknown
        );

        for article in articles {
            let is_read = article
                .versions()
                .iter()
                .any(|version| version.publication().is_some())
                && article.is_on_site();
            let named = name(article.id()).await.expect("an answer");
            assert_eq!(matches!(named, WritingName::Published { .. }), is_read);
        }
    }
}
