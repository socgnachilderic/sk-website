//! The articles: the list filtered by topic, and each article in the
//! reader's language, or a word on where to read it.

mod article_page;
mod articles_page;
mod card;
mod topics;

pub(crate) use article_page::ArticlePage;
pub(crate) use articles_page::ArticlesPage;
pub(crate) use card::language_mark;
