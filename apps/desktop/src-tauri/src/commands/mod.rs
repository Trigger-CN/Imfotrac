pub mod batch;
pub mod import;
pub mod preview;

#[tauri::command]
pub fn capabilities(
    state: tauri::State<'_, crate::state::AppState>,
) -> Vec<imgconv_core::Capability> {
    state.engines.capabilities()
}
