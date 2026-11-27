use crate::state::AppState;
use std::{path::PathBuf, sync::atomic::Ordering};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

pub fn start_scan(
    app: tauri::AppHandle,
    inputs: Vec<PathBuf>,
    recursive: bool,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    if state.scan_running.swap(true, Ordering::SeqCst) {
        return Err("正在扫描，请先等待或取消".into());
    }
    state.scan_cancel.store(false, Ordering::Relaxed);
    let _ = app.emit("scan-started", ());
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let excluded = state.output.lock().unwrap().clone();
        let result = imgconv_core::scan(
            &inputs,
            recursive,
            excluded.as_deref(),
            &state.scan_cancel,
            |asset| {
                state
                    .assets
                    .lock()
                    .unwrap()
                    .insert(asset.id.clone(), asset.clone());
                let _ = app.emit("scan-item", asset);
            },
        );
        state.scan_running.store(false, Ordering::SeqCst);
        match result {
            Ok(scan) => {
                let _ = app.emit(
                    "scan-finished",
                    serde_json::json!({"issues":scan.issues,"cancelled":scan.cancelled}),
                );
            }
            Err(e) => {
                let _ = app.emit(
                    "scan-finished",
                    serde_json::json!({"issues":[e.to_string()],"cancelled":false}),
                );
            }
        }
    });
    Ok(())
}
#[tauri::command]
pub async fn choose_inputs(
    app: tauri::AppHandle,
    directory: bool,
    recursive: bool,
) -> Result<(), String> {
    let cloned = app.clone();
    let paths = tauri::async_runtime::spawn_blocking(move || {
        if directory {
            cloned
                .dialog()
                .file()
                .blocking_pick_folder()
                .map(|p| vec![p])
        } else {
            cloned
                .dialog()
                .file()
                .add_filter("图片", &["png", "jpg", "jpeg", "webp"])
                .blocking_pick_files()
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    if let Some(paths) = paths {
        let paths = paths
            .into_iter()
            .map(|p| p.into_path().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        start_scan(app, paths, recursive)?;
    }
    Ok(())
}
#[tauri::command]
pub fn cancel_scan(state: tauri::State<'_, AppState>) {
    state.scan_cancel.store(true, Ordering::Relaxed);
}
#[tauri::command]
pub async fn choose_output(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let cloned = app.clone();
    let picked =
        tauri::async_runtime::spawn_blocking(move || cloned.dialog().file().blocking_pick_folder())
            .await
            .map_err(|e| e.to_string())?;
    let path = picked
        .map(|p| p.into_path().map_err(|e| e.to_string()))
        .transpose()?;
    if let Some(path) = path {
        let display = path.to_string_lossy().into_owned();
        let state = app.state::<AppState>();
        state
            .settings
            .lock()
            .unwrap()
            .save_output(Some(path.clone()))?;
        *state.output.lock().unwrap() = Some(path);
        Ok(Some(display))
    } else {
        Ok(None)
    }
}
#[tauri::command]
pub fn clear_output(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.settings.lock().unwrap().save_output(None)?;
    *state.output.lock().unwrap() = None;
    Ok(())
}
