//! Blog bounded context — application layer.
//!
//! Use cases over the [`ArticleRepository`] and [`TopicRepository`] ports.
//! Readers get the published text of each article, in their language when
//! it is told in it, in the other one otherwise, said so; the owner also
//! gets the drafts. They return plain DTOs; a body travels as its
//! [`Document`], which the presentation layer renders.
//!
//! [`ArticleRepository`]: blog_domain::ArticleRepository
//! [`TopicRepository`]: blog_domain::TopicRepository
//! [`Document`]: blog_domain::Document

pub mod commands;
mod dto;
mod error;
pub mod queries;
#[cfg(test)]
mod testing;

pub use blog_domain::Form;
pub use dto::{
    ArticleCard, ArticleDto, ArticleLine, ArticleList, ArticleLookup, EditableArticle,
    EditableVersion, LineVersion, OwnerTopic, TopicDto, TopicFacet,
};
pub use error::BlogError;
