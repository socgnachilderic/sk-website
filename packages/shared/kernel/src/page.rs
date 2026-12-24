use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Which page of a list to read: numbered from 1, a few rows at a time.
/// Every list is cut on the server; the browser only ever holds one page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRequest {
    page: u32,
    size: u32,
}

impl PageRequest {
    pub const DEFAULT_SIZE: u32 = 20;
    pub const LARGEST_SIZE: u32 = 100;

    /// Page `page` of `size` rows, both brought back within bounds: from the
    /// first page, 1 to [`Self::LARGEST_SIZE`] rows.
    pub fn new(page: u32, size: u32) -> Self {
        Self {
            page: page.max(1),
            size: size.clamp(1, Self::LARGEST_SIZE),
        }
    }

    pub fn page(self) -> u32 {
        self.page
    }

    pub fn size(self) -> u32 {
        self.size
    }

    /// How many rows come before this page, for `OFFSET`.
    pub fn offset(self) -> i64 {
        i64::from(self.page - 1) * i64::from(self.size)
    }

    /// How many rows it holds at most, for `LIMIT`.
    pub fn limit(self) -> i64 {
        i64::from(self.size)
    }
}

impl Default for PageRequest {
    fn default() -> Self {
        Self::new(1, Self::DEFAULT_SIZE)
    }
}

/// One page of a list, with what the reader needs to move through it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Rows in the whole list, every page together.
    pub total: u64,
    pub request: PageRequest,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, total: u64, request: PageRequest) -> Self {
        Self {
            items,
            total,
            request,
        }
    }

    /// At least one, so that an empty list still reads as page 1 of 1.
    pub fn pages(&self) -> u32 {
        let pages = self.total.div_ceil(u64::from(self.request.size())).max(1);
        u32::try_from(pages).unwrap_or(u32::MAX)
    }

    pub fn has_previous(&self) -> bool {
        self.request.page() > 1
    }

    pub fn has_next(&self) -> bool {
        self.request.page() < self.pages()
    }

    /// The same page, each row turned into something else.
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            total: self.total,
            request: self.request,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SortOrder {
    Ascending,
    Descending,
}

/// How a list is sorted: by one of the fields that list allows, never a
/// free name, so a query only ever orders by what its code wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Sort<F> {
    pub field: F,
    pub order: SortOrder,
}

impl<F> Sort<F> {
    pub const fn ascending(field: F) -> Self {
        Self {
            field,
            order: SortOrder::Ascending,
        }
    }

    pub const fn descending(field: F) -> Self {
        Self {
            field,
            order: SortOrder::Descending,
        }
    }
}

/// Written the way addresses carry it: the field's name, after a `-` when
/// it runs from the highest down (`sent`, `-sent`).
impl<F: fmt::Display> fmt::Display for Sort<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.order == SortOrder::Descending {
            f.write_str("-")?;
        }

        self.field.fmt(f)
    }
}

impl<F: FromStr> FromStr for Sort<F> {
    type Err = F::Err;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.strip_prefix('-') {
            Some(field) => field.parse().map(Self::descending),
            None => text.parse().map(Self::ascending),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Field {
        Sent,
    }

    impl fmt::Display for Field {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("sent")
        }
    }

    impl FromStr for Field {
        type Err = ();

        fn from_str(text: &str) -> Result<Self, ()> {
            (text == "sent").then_some(Self::Sent).ok_or(())
        }
    }

    #[test]
    fn a_request_stays_within_bounds() {
        assert_eq!(PageRequest::new(0, 0), PageRequest::new(1, 1));
        assert_eq!(PageRequest::new(3, 500).size(), PageRequest::LARGEST_SIZE);
        assert_eq!(PageRequest::new(3, 20).offset(), 40);
        assert_eq!(PageRequest::new(3, 20).limit(), 20);
    }

    #[test]
    fn a_page_knows_where_it_stands() {
        let middle = Page::new(vec![1, 2], 45, PageRequest::new(2, 20));
        let empty = Page::<u8>::new(vec![], 0, PageRequest::default());

        assert_eq!(middle.pages(), 3);
        assert!(middle.has_previous() && middle.has_next());
        assert_eq!(empty.pages(), 1);
        assert!(!empty.has_previous() && !empty.has_next());
        assert_eq!(middle.map(|n| n * 10).items, [10, 20]);
    }

    #[test]
    fn a_sort_reads_and_writes_as_addresses_carry_it() {
        assert_eq!("-sent".parse(), Ok(Sort::descending(Field::Sent)));
        assert_eq!("sent".parse(), Ok(Sort::ascending(Field::Sent)));
        assert_eq!("-title".parse::<Sort<Field>>(), Err(()));
        assert_eq!(Sort::descending(Field::Sent).to_string(), "-sent");
    }
}
