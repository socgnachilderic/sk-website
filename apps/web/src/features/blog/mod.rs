//! The owner's articles, read from the blog bounded context: the list by
//! topic, each article in the reader's language, and the ones the home page
//! puts forward.

mod api;
mod model;

pub(crate) use api::{fetch_article, fetch_articles, fetch_featured_articles};
pub(crate) use model::{ArticleAnswer, ArticleCardView, ArticleView, ArticlesView, TopicView};
