//! Handlers for `/api/v1/job-titles` (route 7).

use axum::extract::State;

use crate::api::dto::job_title::JobTitlePage;
use crate::api::extract::{Json, Query};
use crate::api::paging::PageQuery;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/job-titles?q=&cursor=&limit=`: the general titles a role can have.
pub async fn list_job_titles(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
) -> ApiResult<Json<JobTitlePage>> {
    let request = page.parse()?;
    Ok(Json(state.job_title.list(&request).await?.into()))
}
