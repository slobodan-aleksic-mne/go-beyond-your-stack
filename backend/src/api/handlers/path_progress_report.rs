//! Handlers for `/api/v1/users/{user_id}/paths/{path_id}/progress-reports` (route 50).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::path_progress_report::PathProgressReportList;
use crate::api::extract::{Json, Path, UserParam};
use crate::domain::UserPathId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET …/paths/{path_id}/progress-reports`: the current path's one report.
pub async fn list_path_progress_reports(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, path)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<PathProgressReportList>> {
    let report = state
        .path_progress_report
        .list(user, UserPathId(path))
        .await?;
    Ok(Json(PathProgressReportList {
        items: vec![report.into()],
    }))
}
