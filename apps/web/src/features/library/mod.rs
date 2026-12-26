//! What the owner reads and publishes elsewhere, as they manage it: the
//! quotes and the step of the journey each illustrates, the books of the
//! reading notebook, the publications put forward on the home page.

mod books;
mod posts;
mod quotes;

use serde::{Deserialize, Serialize};

pub(crate) use books::{BookEntry, list_owner_books, move_book, remove_book, save_book};
pub(crate) use posts::{NETWORKS, PostEntry, list_owner_posts, move_post, remove_post, save_post};
pub(crate) use quotes::{
    JOURNEY_STEPS, QuoteEntry, QuoteText, illustrate_step, list_owner_quotes, remove_quote,
    save_quote,
};

/// Which way an entry moves in its list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Way {
    Up,
    Down,
}

#[cfg(feature = "ssr")]
impl From<Way> for site_application::commands::Towards {
    fn from(way: Way) -> Self {
        match way {
            Way::Up => Self::Start,
            Way::Down => Self::End,
        }
    }
}

/// Reads a value sent by a form, refused with the rule it breaks.
#[cfg(feature = "ssr")]
pub(crate) fn parsed<T: std::str::FromStr<Err: std::fmt::Display>>(
    value: &str,
) -> Result<T, crate::shared::error::AppError> {
    value
        .trim()
        .parse()
        .map_err(|error| crate::shared::error::AppError::rule(&error))
}
