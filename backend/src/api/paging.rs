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
    pub q: Option<String>,
    pub cursor: Option<String>,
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
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
    #[ts(type = "number")]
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
