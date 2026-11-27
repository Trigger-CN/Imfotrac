use crate::state::AppState;
use imgconv_core::{BatchOptions, PlannedJob};
use std::sync::atomic::Ordering;
use tauri::{Emitter, Manager};

fn plan(
    state: &AppState,
    ids: &[String],
    mut options: BatchOptions,
) -> Result<imgconv_core::Plan, String> {
    if state.scan_running.load(Ordering::SeqCst) {
        return Err("请等待扫描结束再启动批次".into());
    }
    options.output = state.output.lock().unwrap().clone();
    state
        .engines
        .validate(&options.spec)
        .map_err(|e| e.to_string())?;
    let assets = state.assets.lock().unwrap();
    let selected = ids
        .iter()
        .map(|id| assets.get(id).cloned().ok_or("未知图片 ID".to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    imgconv_core::create_plan(&selected, options).map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn plan_batch(
    app: tauri::AppHandle,
    ids: Vec<String>,
    options: BatchOptions,
) -> Result<Vec<PlannedJob>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        plan(&app.state::<AppState>(), &ids, options).map(|p| p.jobs)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn start_batch(
    app: tauri::AppHandle,
    ids: Vec<String>,
    mut options: BatchOptions,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    if state.scan_running.load(Ordering::SeqCst) {
        return Err("请等待扫描结束".into());
    }
    if state.batch_running.swap(true, Ordering::SeqCst) {
        return Err("已有运行中的批次".into());
    }
    state.batch_cancel.store(false, Ordering::Relaxed);
    options.output = state.output.lock().unwrap().clone();
    let state_app = app.clone();
    let prepared = tauri::async_runtime::spawn_blocking(move || {
        let state = state_app.state::<AppState>();
        let assets = state.assets.lock().unwrap();
        let selected = ids
            .iter()
            .map(|id| assets.get(id).cloned().ok_or("未知图片 ID".to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        state
            .engines
            .validate(&options.spec)
            .map_err(|e| e.to_string())?;
        imgconv_core::create_plan(&selected, options).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|p| p);
    let prepared = match prepared {
        Ok(p) => p,
        Err(e) => {
            state.batch_running.store(false, Ordering::SeqCst);
            return Err(e);
        }
    };
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let result = imgconv_core::run(&prepared, &state.engines, &state.batch_cancel, |result| {
            let _ = app.emit("job-result", result);
        })
        .map_err(|e| e.to_string());
        state.batch_running.store(false, Ordering::SeqCst);
        match result {
            Ok(summary) => {
                let _ = app.emit("batch-finished", serde_json::json!({"summary":summary}));
            }
            Err(e) => {
                let _ = app.emit("batch-finished", serde_json::json!({"error":e}));
            }
        }
    });
    Ok(())
}
#[tauri::command]
pub fn cancel_batch(state: tauri::State<'_, AppState>) {
    state.batch_cancel.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub async fn confirm_overwrite(app: tauri::AppHandle) -> Result<bool, String> {
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .message("将替换已有的非源输出文件，是否继续？")
            .title("确认覆盖")
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancel)
            .blocking_show()
    })
    .await
    .map_err(|e| e.to_string())
}
