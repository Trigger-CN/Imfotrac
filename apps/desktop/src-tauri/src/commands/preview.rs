use crate::state::AppState;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tauri::Manager;

#[derive(serde::Serialize)]
struct PreviewMetadata {
    original_length: usize,
    original_mime: &'static str,
    converted_mime: &'static str,
    output_bytes: Option<u64>,
    width: u32,
    height: u32,
    exact: bool,
    revision: u64,
}

fn response(result: imgconv_core::Preview, revision: u64) -> Result<tauri::ipc::Response, String> {
    let metadata = serde_json::to_vec(&PreviewMetadata {
        original_length: result.original.len(),
        original_mime: result.original_mime,
        converted_mime: result.converted_mime,
        output_bytes: result.output_bytes,
        width: result.width,
        height: result.height,
        exact: result.exact,
        revision,
    })
    .map_err(|e| e.to_string())?;
    // One binary IPC body: little-endian metadata length, JSON metadata, then two encoded images.
    let mut body =
        Vec::with_capacity(4 + metadata.len() + result.original.len() + result.converted.len());
    body.extend_from_slice(&(metadata.len() as u32).to_le_bytes());
    body.extend(metadata);
    body.extend(result.original);
    body.extend(result.converted);
    Ok(tauri::ipc::Response::new(body))
}

#[tauri::command]
pub async fn request_preview(
    app: tauri::AppHandle,
    id: String,
    spec: imgconv_core::Spec,
    exact: bool,
    revision: u64,
) -> Result<tauri::ipc::Response, String> {
    let state = app.state::<AppState>();
    state.preview_revision.store(revision, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut previous = state.preview_cancel.lock().unwrap();
        previous.store(true, Ordering::Relaxed);
        *previous = cancel.clone();
    }
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let mut cache = state.preview_lock.lock().unwrap();
        if cancel.load(Ordering::Relaxed) {
            return Err("预览已过期".into());
        }
        let asset = state
            .assets
            .lock()
            .unwrap()
            .get(&id)
            .cloned()
            .ok_or("未知图片 ID")?;
        let result = cache
            .preview(&asset.path, &spec, &state.engines, exact, &cancel)
            .map_err(|e| e.to_string())?;
        if state.preview_revision.load(Ordering::SeqCst) != revision {
            return Err("预览已过期".into());
        }
        response(result, revision)
    })
    .await
    .map_err(|e| e.to_string())?
}
