//! The paged-list contract on the wire: `?q=&cursor=&limit=` in, `{ items, nextCursor, total }`
//! out (backend/DTOS.md `PageQuery`, `Page<T>`). The rules live in `domain::paging`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::domain::{self, PageRequest};
use crate::error::ApiError;
use crate::services::ServiceError;

/// Query parameters of every paged list.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PageQuery {
    /// Search text; empty or missing lists everything.
    pub q: Option<String>,
    /// Where the page starts: the `nextCursor` of the page before.
    pub cursor: Option<String>,
    /// How many items, 1–50 (default 20).
    pub limit: Option<u32>,
}

impl PageQuery {
    /// The checked request; a bad cursor or limit is a 422 with `fields`.
    pub fn parse(&self) -> Result<PageRequest, ApiError> {
        PageRequest::parse(self.q.as_deref(), self.cursor.as_deref(), self.limit)
            .map_err(|errors| ServiceError::from(errors).into())
    }
}

/// One page of any list (`<Entity>Page` in DTOS.md is `Page<Entity>`).
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Page<T> {
    /// This page's items, in the API's order.
    pub items: Vec<T>,
    /// The cursor of the next page; `null` on the last page.
    pub next_cursor: Option<String>,
    #[ts(type = "number")]
    /// How many items match in all.
    pub total: u64,
}

impl<D, T: From<D>> From<domain::Page<D>> for Page<T> {
    fn from(page: domain::Page<D>) -> Self {
        let page = page.map(T::from);
        Self {
            items: page.items,
            next_cursor: page.next_cursor,
            total: page.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::{http::StatusCode, response::IntoResponse};

    use super::*;

    #[test]
    fn a_valid_query_becomes_a_request() {
        let query = PageQuery {
            q: Some(" dja ".into()),
            cursor: Some("20".into()),
            limit: Some(10),
        };
        let request = query.parse().unwrap();
        assert_eq!(
            (request.q.as_str(), request.offset, request.limit),
            ("dja", 20, 10)
        );
    }

    #[test]
    fn an_invalid_query_is_422_with_fields() {
        let query = PageQuery {
            limit: Some(0),
            ..PageQuery::default()
        };
        let response = query.parse().unwrap_err().into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn a_domain_page_becomes_the_wire_page() {
        let request = PageRequest::parse(None, None, Some(2)).unwrap();
        let page: Page<String> = domain::Page::new(vec!["a", "b"], 3, &request).into();
        let json = serde_json::to_value(&page).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"items": ["a", "b"], "nextCursor": "2", "total": 3})
        );
    }
}
