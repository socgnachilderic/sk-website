//! Blog bounded context: the owner's articles.
//!
//! An [`Article`] is one piece of writing told in one or both languages. Each
//! [`Version`] keeps the text being written apart from the text readers get:
//! the owner writes a draft, publishing copies it for readers, and later
//! changes stay a draft until published again. Articles are filed under
//! [`Topic`]s, a list the owner manages, and some are featured on the home
//! page. Its [`Form`] says whether it is an article to read or a workshop to
//! do: the two are listed apart.

mod article;
mod error;
mod form;
mod repository;
mod topic;

pub use article::{Article, Draft, Publication, Version};
pub use error::ValidationError;
pub use form::Form;
pub use repository::{ArticleRepository, TopicRepository};
pub use sk_document::{Block, Document, Inline};
pub use sk_kernel::{Language, Slug};
pub use topic::Topic;
