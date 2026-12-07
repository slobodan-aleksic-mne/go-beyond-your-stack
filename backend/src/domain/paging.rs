//! Paging for every dropdown list: `q`, an offset `cursor` and `limit` (1–50) in,
//! `{ items, next_cursor, total }` out. Pure: the API parses, repositories fetch, this decides.

use crate::domain::validation::{FieldErrors, NAME_MAX};

/// Items per page when the request names no limit.
pub const DEFAULT_LIMIT: u32 = 20;
/// The most items one page may hold.
pub const MAX_LIMIT: u32 = 50;

/// A validated page request. `q` is trimmed and capped; empty means "no search".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRequest {
    /// The search text, trimmed and capped at 80 characters.
    pub q: String,
    /// How many items to skip.
    pub offset: u32,
    /// How many items to return.
    pub limit: u32,
}

impl PageRequest {
    /// Checks the raw query values; a bad cursor or limit is a field error (422).
    pub fn parse(
        q: Option<&str>,
        cursor: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Self, FieldErrors> {
        let mut errors = FieldErrors::default();
        let offset = match cursor.map(str::parse::<u32>) {
            None => 0,
            Some(Ok(offset)) => offset,
            Some(Err(_)) => {
                errors.add("cursor", "The cursor is not valid.");
                0
            }
        };
        let limit = limit.unwrap_or(DEFAULT_LIMIT);
        if !(1..=MAX_LIMIT).contains(&limit) {
            errors.add(
                "limit",
                format!("Ask for 1 to {MAX_LIMIT} items at a time."),
            );
        }
        let q = q
            .unwrap_or_default()
            .trim()
            .chars()
            .take(NAME_MAX)
            .collect();
        errors.finish()?;
        Ok(Self { q, offset, limit })
    }
}

/// One page of items, with the cursor of the next page (`None` on the last).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    /// The items on this page.
    pub items: Vec<T>,
    /// The offset of the next page as text; `None` on the last page.
    pub next_cursor: Option<String>,
    /// How many items match in all.
    pub total: u64,
}

impl<T> Page<T> {
    #[must_use]
    /// The page of `items` that `request` asked for, out of `total`.
    pub fn new(items: Vec<T>, total: u64, request: &PageRequest) -> Self {
        let next = u64::from(request.offset) + items.len() as u64;
        let next_cursor = (next < total).then(|| next.to_string());
        Self {
            items,
            next_cursor,
            total,
        }
    }

    /// The page `request` asks for out of every match, in order.
    #[must_use]
    pub fn slice(all: Vec<T>, request: &PageRequest) -> Self {
        let total = all.len() as u64;
        let start = usize::try_from(request.offset).unwrap_or(usize::MAX);
        let items = all
            .into_iter()
            .skip(start)
            .take(request.limit as usize)
            .collect();
        Self::new(items, total, request)
    }

    /// The same page with every item converted (domain → DTO).
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            next_cursor: self.next_cursor,
            total: self.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_the_first_page() {
        let request = PageRequest::parse(None, None, None).unwrap();
        assert_eq!(
            request,
            PageRequest {
                q: String::new(),
                offset: 0,
                limit: DEFAULT_LIMIT
            }
        );
    }

    #[test]
    fn trims_and_caps_the_search_text() {
        let long = format!("  {}  ", "a".repeat(200));
        let request = PageRequest::parse(Some(&long), None, None).unwrap();
        assert_eq!(request.q.len(), NAME_MAX);
    }

    #[test]
    fn rejects_a_bad_cursor_and_limit_together() {
        let errors = PageRequest::parse(None, Some("x"), Some(51)).unwrap_err();
        assert!(errors.get("cursor").is_some());
        assert!(errors.get("limit").is_some());
        assert!(PageRequest::parse(None, None, Some(0)).is_err());
    }

    #[test]
    fn next_cursor_points_after_the_page_and_ends_on_the_last() {
        let request = PageRequest::parse(None, Some("20"), Some(20)).unwrap();
        let middle = Page::new(vec![0; 20], 45, &request);
        assert_eq!(middle.next_cursor.as_deref(), Some("40"));
        let last = Page::new(vec![0; 5], 25, &request);
        assert_eq!(last.next_cursor, None);
        assert_eq!(Page::new(Vec::<u8>::new(), 0, &request).map(|x| x).total, 0);
        let sliced = Page::slice((0..45).collect(), &request);
        assert_eq!(
            (sliced.items[0], sliced.items.len(), sliced.total),
            (20, 20, 45)
        );
        let past = PageRequest::parse(None, Some("90"), Some(20)).unwrap();
        assert_eq!(Page::slice(vec![1, 2], &past).items.len(), 0);
    }
}
