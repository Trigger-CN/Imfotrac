#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod commands;
mod state;
use std::sync::atomic::Ordering;
use tauri::Manager;

fn main() {
    let mut context = tauri::generate_context!();
    if let Some(directory) = std::env::var_os("IMGCONV_DATA_DIR") {
        context.config_mut().app.app_directories_override = Some(
            tauri::utils::config::AppDirectoriesOverride::Root(directory.into()),
        );
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::capabilities,
            commands::import::choose_inputs,
            commands::import::choose_output,
            commands::import::clear_output,
            commands::import::cancel_scan,
            commands::batch::plan_batch,
            commands::batch::start_batch,
            commands::batch::cancel_batch,
            commands::batch::confirm_overwrite,
            commands::preview::request_preview
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                if let Err(error) =
                    commands::import::start_scan(window.app_handle().clone(), paths.clone(), true)
                {
                    use tauri::Emitter;
                    let _ = window.emit(
                        "scan-finished",
                        serde_json::json!({"issues":[error],"cancelled":false}),
                    );
                }
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<state::AppState>();
                if state.batch_running.load(Ordering::SeqCst)
                    || state.scan_running.load(Ordering::SeqCst)
                {
                    api.prevent_close();
                    state.batch_cancel.store(true, Ordering::Relaxed);
                    state.scan_cancel.store(true, Ordering::Relaxed);
                }
            }
        })
        .run(context)
        .expect("无法启动 imgConv");
}
