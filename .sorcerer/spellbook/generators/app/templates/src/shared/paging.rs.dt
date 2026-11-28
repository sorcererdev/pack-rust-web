//! Lists a page at a time: which page a request asks for (`?page=2`, counted from 1), and one
//! page of rows with whether another follows.

use serde::Deserialize;

/// The page a person asked for, counted from 1. Page 0 and a missing `?page=` are page 1.
///
/// Example: with 50 rows a page, page 3 starts after the first 100 rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageNumber(u32);

impl PageNumber {
    pub fn new(number: u32) -> PageNumber {
        PageNumber(number.max(1))
    }

    pub fn first() -> PageNumber {
        PageNumber(1)
    }

    pub fn number(self) -> u32 {
        self.0
    }

    /// How many rows come before this page when a page holds `size` rows.
    pub fn offset(self, size: u32) -> u32 {
        (self.0 - 1).saturating_mul(size)
    }
}

/// The query string of a list's address: `?page=2`. A handler takes `Query(query): Query<PageQuery>`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PageQuery {
    pub page: Option<u32>,
}

impl PageQuery {
    pub fn page_number(&self) -> PageNumber {
        PageNumber::new(self.page.unwrap_or(1))
    }
}

/// One page of a list: its rows, its number, and whether a next page has rows.
/// `shared/components/pagination.html` draws its links from a `listing` of this type.
#[derive(Debug, Clone, PartialEq)]
pub struct Listing<T> {
    pub rows: Vec<T>,
    pub page: u32,
    pub has_next: bool,
}

impl<T> Listing<T> {
    /// The page from `rows`, fetched as at most `size + 1` rows: the extra row only says that a
    /// next page exists, and is dropped.
    ///
    /// Example: with `size` 2, rows `[a, b, c]` make the page `[a, b]` with a next page.
    pub fn of(rows: Vec<T>, page: PageNumber, size: u32) -> Listing<T> {
        let size = usize::try_from(size).unwrap_or(usize::MAX);
        let has_next = rows.len() > size;
        Listing {
            rows: rows.into_iter().take(size).collect(),
            page: page.number(),
            has_next,
        }
    }
}

#[cfg(test)]
#[path = "paging_test.rs"]
mod tests;
