//! The owner's articles, read from the blog bounded context: the list by
//! topic, each article in the reader's language, and the ones the home page
//! puts forward; and, for the owner, the articles being written and how they
//! are filed.

mod api;
mod filing;
mod form;
mod listing;
mod model;
mod shelving;
mod writing;

pub(crate) use api::{fetch_article, fetch_articles, fetch_featured_articles};
pub(crate) use filing::{
    OwnerTopicView, feature_article, file_article, list_owner_topics, name_topic, remove_topic,
};
pub(crate) use form::Form;
pub(crate) use listing::ARTICLE_LIST;
pub(crate) use model::{ArticleAnswer, ArticleCardView, ArticleView, ArticlesView, TopicView};
pub(crate) use shelving::{empty_article_trash, shelve_article};
pub(crate) use writing::{
    ArticleEditorView, ArticleLineView, Standing, VersionView, create_article,
    fetch_article_editor, list_article_lines, publish_article, save_article,
};
