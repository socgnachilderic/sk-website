//! A list the server pages, filters and sorts: what the browser asks for
//! (taken from the page's address) and the page it receives, with how many
//! each filter keeps.

#[cfg(feature = "ssr")]
mod serve;

use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
pub(crate) use serve::Rules;

/// What a list asks for: the text typed, the filter chosen, the order
/// (`title`, `-read`…) and the page, counted from 1. Anything the server
/// does not know falls back to the list's default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct ListQuery {
    pub(crate) text: String,
    pub(crate) filter: String,
    pub(crate) sort: String,
    pub(crate) page: u32,
}

/// What a list may be filtered and sorted by, as its address and its
/// query spell it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ListShape {
    /// Its filters, the default first.
    pub(crate) filters: &'static [&'static str],
    /// The orders its columns give (`title`, `-read`…); none is the list's
    /// own order.
    pub(crate) sorts: &'static [&'static str],
}

/// One page of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Listing<T> {
    pub(crate) items: Vec<T>,
    /// How many the filter and the text keep, on every page.
    pub(crate) total: usize,
    /// The page given, counted from 1: the last one when more was asked.
    pub(crate) page: u32,
    pub(crate) pages: u32,
    /// How many each filter keeps with the text typed, in the list's order.
    pub(crate) counts: Vec<(String, usize)>,
}

impl<T> Listing<T> {
    /// How many `filter` keeps, when the server counted it.
    pub(crate) fn count(&self, filter: &str) -> Option<usize> {
        self.counts
            .iter()
            .find(|(value, _)| value == filter)
            .map(|(_, count)| *count)
    }
}
