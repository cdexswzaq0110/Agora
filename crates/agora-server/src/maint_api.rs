//! 維護 (v0.8, ADR-0008): a project's deliveries, backlog, regression checks, impact.

use agora_core::engine::{ChangeRequest, NewItem};
use agora_core::maintenance::ItemStatus;
use agora_core::quick::Preset;
use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{ApiError, ApiResult, AppState};

pub(crate) async fn project_maintenance(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.maintenance(&id).await?)))
}

#[derive(Deserialize)]
pub(crate) struct ImpactQuery {
    path: String,
}

pub(crate) async fn project_impact(State(st): State<AppState>, Path(id): Path<String>, Query(q): Query<ImpactQuery>) -> ApiResult<Value> {
    Ok(Json(json!({ "path": q.path, "hits": st.engine.impact(&id, &q.path)? })))
}

pub(crate) async fn report_item(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<NewItem>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.report_item(&id, b)?)))
}

#[derive(Deserialize)]
pub(crate) struct ItemPatch {
    status: ItemStatus,
}

pub(crate) async fn update_item(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<ItemPatch>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.set_item_status(&id, b.status)?)))
}

#[derive(Deserialize, Default)]
pub(crate) struct StartItem {
    #[serde(default)]
    preset: Option<Preset>,
}

pub(crate) async fn start_item(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<StartItem>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.start_item(&id, b.preset).await?)))
}

pub(crate) async fn get_delivery(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    if !agora_core::maintenance::valid_delivery_id(&id) {
        return Err(ApiError::not_found("找不到交付紀錄"));
    }
    match st.engine.delivery_view(&id).await {
        Ok(v) => Ok(Json(json!(v))),
        Err(e) if e.to_string().contains("找不到") => Err(ApiError::not_found(format!("{e:#}"))),
        Err(e) => Err(e.into()),
    }
}

pub(crate) async fn recheck_delivery(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.start_recheck(&id).await?)))
}

pub(crate) async fn change_delivery(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<ChangeRequest>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.start_change(&id, b).await?)))
}

// ------------------------------------------------------------------ deleting (v0.8.2)
// Only Agora's records go; folders and files on disk are never touched.

pub(crate) async fn delete_session(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.delete_session(&id).await?)))
}

pub(crate) async fn delete_workflow(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.delete_workflow(&id).await?)))
}

pub(crate) async fn delete_project(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.delete_project(&id).await?)))
}

// ------------------------------------------------------------------ 議題 (v0.9)

#[derive(Deserialize)]
pub(crate) struct IssueQuery {
    #[serde(default)]
    project: Option<String>,
}

pub(crate) async fn list_issues(State(st): State<AppState>, Query(q): Query<IssueQuery>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.issues(q.project.as_deref()))))
}

pub(crate) async fn create_issue(State(st): State<AppState>, Json(b): Json<agora_core::engine::NewIssue>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.create_issue(b)?)))
}

pub(crate) async fn get_issue(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    st.engine.issue(&id).map(|i| Json(json!(i))).map_err(|e| ApiError::not_found(format!("{e:#}")))
}

#[derive(Deserialize)]
pub(crate) struct IssuePatch {
    status: agora_core::issues::IssueStatus,
}

pub(crate) async fn update_issue(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<IssuePatch>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.set_issue_status(&id, b.status)?)))
}

pub(crate) async fn delete_issue(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    st.engine.delete_issue(&id)?;
    Ok(Json(json!({ "ok": true })))
}

pub(crate) async fn discuss_issue(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.discuss_issue(&id).await?)))
}

pub(crate) async fn promote_issue(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<agora_core::engine::PromoteIssue>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.promote_issue(&id, b).await?)))
}
