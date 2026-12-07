//! v0.10 稍後看 endpoints: paste links or text, upload images and videos, mark as read, retry,
//! and point the Obsidian vault. The notes themselves are written by the engine into the vault.

use super::*;
use agora_core::engine::MAX_UPLOAD_BYTES;

pub(crate) async fn inbox_list(State(st): State<AppState>) -> Json<Value> {
    Json(json!(st.engine.inbox_view()))
}

#[derive(Deserialize)]
pub(crate) struct InboxText {
    text: String,
}

pub(crate) async fn inbox_add(State(st): State<AppState>, Json(b): Json<InboxText>) -> ApiResult<Value> {
    Ok(Json(json!({ "items": st.engine.inbox_add_text(&b.text)? })))
}

/// The raw file (`Content-Type: application/octet-stream`), its name URL-encoded in
/// `X-File-Name`. Not JSON so a 100 MB video is not base64-inflated; the guard still requires
/// a same-origin request, and a cross-site page cannot send this content type without CORS.
pub(crate) async fn inbox_upload(State(st): State<AppState>, headers: HeaderMap, body: axum::body::Bytes) -> ApiResult<Value> {
    let raw = headers.get("x-file-name").and_then(|v| v.to_str().ok()).unwrap_or("檔案");
    let name = percent_decode(raw);
    Ok(Json(json!(st.engine.inbox_add_file(&name, &body)?)))
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[derive(Deserialize)]
pub(crate) struct InboxMark {
    read: bool,
}

pub(crate) async fn inbox_mark(State(st): State<AppState>, Path(id): Path<String>, Json(b): Json<InboxMark>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.inbox_mark(&id, b.read)?)))
}

pub(crate) async fn inbox_retry(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    Ok(Json(json!(st.engine.inbox_retry(&id)?)))
}

pub(crate) async fn inbox_remove(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    st.engine.inbox_remove(&id)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub(crate) struct InboxVault {
    path: String,
}

/// Local only (under `LOCAL_ONLY_PREFIX`): where notes are written is this machine's business.
pub(crate) async fn inbox_vault(State(st): State<AppState>, Json(b): Json<InboxVault>) -> ApiResult<Value> {
    let p = st.engine.set_inbox_vault(&b.path)?;
    Ok(Json(json!({ "vault": p.display().to_string() })))
}

/// Local only: this names a program Agora will run.
pub(crate) async fn inbox_whisper(State(st): State<AppState>, Json(b): Json<InboxVault>) -> ApiResult<Value> {
    Ok(Json(json!({ "whisper_python": st.engine.set_whisper_python(&b.path).await? })))
}

/// The note's attachment (a pasted image, a video's first frame) for the list's thumbnail. Only
/// the path the engine recorded for this item is ever served.
pub(crate) async fn inbox_attachment(State(st): State<AppState>, Path(id): Path<String>) -> Result<Response, ApiError> {
    let item = st.engine.inbox_view().items.into_iter().find(|i| i.id == id).ok_or_else(|| ApiError::not_found("找不到這一則"))?;
    let rel = item.attachment.ok_or_else(|| ApiError::not_found("這一則沒有附件"))?;
    let bytes = std::fs::read(st.engine.inbox_vault().join(&rel)).map_err(|_| ApiError::not_found("附件已被移動或刪除"))?;
    let ctype = match rel.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        _ => "application/octet-stream",
    };
    let mut resp = (StatusCode::OK, [(header::CONTENT_TYPE, ctype)], bytes).into_response();
    resp.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=3600"));
    Ok(resp)
}

pub(crate) const UPLOAD_LIMIT: usize = MAX_UPLOAD_BYTES + 1024;

#[cfg(test)]
mod tests {
    #[test]
    fn file_names_are_percent_decoded() {
        assert_eq!(super::percent_decode("%E6%88%AA%E5%9C%96%201.png"), "截圖 1.png");
        assert_eq!(super::percent_decode("plain.png"), "plain.png");
        assert_eq!(super::percent_decode("bad%zz.png"), "bad%zz.png");
        assert_eq!(super::percent_decode("end%2"), "end%2");
    }
}
