//! Audience bounded context — domain layer.
//!
//! How much the public site is read, counted without following anyone: a
//! page read adds one to the totals of its day, hour, page and source
//! family. No visitor is ever identified, and no visit leaves a row of its
//! own. Pure rules, no I/O.

mod error;
mod page;
mod repository;
mod robot;
mod source;
mod view;

pub use error::ValidationError;
pub use page::PagePath;
pub use repository::TrafficRepository;
pub use robot::looks_like_robot;
pub use source::{Source, UnknownSource};
pub use view::{HourlyCount, PageView};
