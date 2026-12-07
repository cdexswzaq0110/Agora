//! v0.10 備忘錄 endpoints: 大類 (sticky notes) and the items in them. Paired phones may use all of them.

use super::*;
use agora_core::engine::{MemoColor, MemoGroupPatch};

pub(crate) async fn memo_list(State(st): State<AppState>) -> ApiResult<Value> {
    Ok(Json(json!({ "groups": st.engine.memos()? })))
}

#[derive(Deserialize)]
pub(crate) struct NewGroup {
    title: String,
    #[serde(default)]
    color: MemoColor,
}

pub(crate) async fn memo_add_group(State(st): State<AppState>, Json(b): Json<NewGroup>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.memo_add_group(&b.title, b.color)?)))
}

pub(crate) async fn memo_update_group(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<MemoGroupPatch>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.memo_update_group(&id, b)?)))
}

pub(crate) async fn memo_remove_group(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    st.engine.memo_remove_group(&id)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub(crate) struct NewItem {
    text: String,
}

pub(crate) async fn memo_add_item(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<NewItem>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.memo_add_item(&id, &b.text)?)))
}

#[derive(Deserialize)]
pub(crate) struct ItemPatch {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    done: Option<bool>,
}

pub(crate) async fn memo_update_item(State(st): State<AppState>, Path((id, item)): Path<(String, String)>, Json(b): Json<ItemPatch>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.memo_update_item(&id, &item, b.text.as_deref(), b.done)?)))
}

pub(crate) async fn memo_remove_item(State(st): State<AppState>, Path((id, item)): Path<(String, String)>) -> ApiResult<Value> {
    st.engine.memo_remove_item(&id, &item)?;
    Ok(Json(json!({ "ok": true })))
}

pub(crate) async fn memo_clear_done(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!({ "removed": st.engine.memo_clear_done(&id)? })))
}
