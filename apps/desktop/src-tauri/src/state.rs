use imgconv_core::{Asset, Engines};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64},
    },
};

pub struct AppState {
    pub assets: Mutex<HashMap<String, Asset>>,
    pub output: Mutex<Option<PathBuf>>,
    pub batch_cancel: Arc<AtomicBool>,
    pub batch_running: Arc<AtomicBool>,
    pub scan_cancel: Arc<AtomicBool>,
    pub scan_running: Arc<AtomicBool>,
    pub preview_revision: AtomicU64,
    pub preview_cancel: Mutex<Arc<AtomicBool>>,
    pub preview_lock: Mutex<imgconv_core::PreviewCache>,
    pub engines: Engines,
}
impl Default for AppState {
    fn default() -> Self {
        Self {
            assets: Mutex::default(),
            output: Mutex::default(),
            batch_cancel: Arc::new(AtomicBool::new(false)),
            batch_running: Arc::new(AtomicBool::new(false)),
            scan_cancel: Arc::new(AtomicBool::new(false)),
            scan_running: Arc::new(AtomicBool::new(false)),
            preview_revision: AtomicU64::new(0),
            preview_cancel: Mutex::new(Arc::new(AtomicBool::new(false))),
            preview_lock: Mutex::default(),
            engines: Engines::discover(None),
        }
    }
}
