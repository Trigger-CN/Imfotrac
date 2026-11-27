use imgconv_core::{Conflict, Spec};
use serde::{Deserialize, Serialize};
use std::{io::Write, path::PathBuf};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub spec: Spec,
    pub conflict: Conflict,
    pub recursive: bool,
    pub exact: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            spec: Spec::default(),
            conflict: Conflict::Rename,
            recursive: true,
            exact: false,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub version: u32,
    pub preferences: Preferences,
    pub output: Option<PathBuf>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            preferences: Preferences::default(),
            output: None,
        }
    }
}
#[derive(Serialize)]
pub struct Snapshot {
    pub settings: Settings,
    pub warning: Option<String>,
}
pub struct SettingsStore {
    path: PathBuf,
    settings: Settings,
    warning: Option<String>,
}
impl SettingsStore {
    pub fn load(path: PathBuf) -> Self {
        let loaded = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Settings>(&bytes)
                .map_err(|e| e.to_string())
                .and_then(|settings| {
                    if settings.version != 1 {
                        return Err("不支持的配置版本".into());
                    }
                    settings
                        .preferences
                        .spec
                        .validate()
                        .map_err(|e| e.to_string())?;
                    if settings.output.as_ref().is_some_and(|p| !p.is_absolute()) {
                        return Err("输出目录必须为绝对路径".into());
                    }
                    Ok(settings)
                }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(e.to_string()),
        };
        match loaded {
            Ok(settings) => Self {
                path,
                settings,
                warning: None,
            },
            Err(error) => Self {
                warning: Some(format!(
                    "配置加载失败，暂用默认值且不覆盖原文件。请备份并修复或移走 {} 后重启：{error}",
                    path.display()
                )),
                path,
                settings: Settings::default(),
            },
        }
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            settings: self.settings.clone(),
            warning: self.warning.clone(),
        }
    }
    fn save(&mut self, next: Settings) -> Result<(), String> {
        if let Some(warning) = &self.warning {
            return Err(warning.clone());
        }
        next.preferences
            .spec
            .validate()
            .map_err(|e| e.to_string())?;
        let parent = self.path.parent().ok_or("配置路径无父目录")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
        let bytes = serde_json::to_vec_pretty(&next).map_err(|e| e.to_string())?;
        file.write_all(&bytes)
            .and_then(|_| file.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        file.persist(&self.path).map_err(|e| e.to_string())?;
        self.settings = next;
        Ok(())
    }
    pub fn save_preferences(&mut self, preferences: Preferences) -> Result<(), String> {
        self.save(Settings {
            preferences,
            ..self.settings.clone()
        })
    }
    pub fn save_output(&mut self, output: Option<PathBuf>) -> Result<(), String> {
        self.save(Settings {
            output,
            ..self.settings.clone()
        })
    }
}
#[tauri::command]
pub fn load_settings(state: tauri::State<'_, crate::state::AppState>) -> Snapshot {
    state.settings.lock().unwrap().snapshot()
}
#[tauri::command]
pub fn save_preferences(
    state: tauri::State<'_, crate::state::AppState>,
    preferences: Preferences,
) -> Result<(), String> {
    state.settings.lock().unwrap().save_preferences(preferences)
}

#[tauri::command]
pub fn close_window(
    window: tauri::Window,
    state: tauri::State<'_, crate::state::AppState>,
) -> Result<(), String> {
    use std::sync::atomic::Ordering;
    if state.batch_running.load(Ordering::SeqCst) || state.scan_running.load(Ordering::SeqCst) {
        return Err("请等待任务结束后关闭".into());
    }
    window.destroy().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_round_trip_preserve_output() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut store = SettingsStore::load(path.clone());
        assert!(store.snapshot().warning.is_none());
        assert!(store.snapshot().settings.preferences.recursive);
        store.save_output(Some(dir.path().to_path_buf())).unwrap();
        let mut prefs = Preferences::default();
        prefs.spec.quality = 47;
        prefs.spec.fit = Some([640, 480]);
        prefs.spec.background = [12, 34, 56];
        prefs.conflict = Conflict::Overwrite;
        prefs.recursive = false;
        prefs.exact = true;
        store.save_preferences(prefs).unwrap();
        let saved = SettingsStore::load(path.clone()).snapshot().settings;
        assert_eq!(saved.output.as_deref(), Some(dir.path()));
        assert_eq!(saved.preferences.spec.quality, 47);
        assert_eq!(saved.preferences.spec.fit, Some([640, 480]));
        assert_eq!(saved.preferences.spec.background, [12, 34, 56]);
        assert_eq!(saved.preferences.conflict, Conflict::Overwrite);
        assert!(!saved.preferences.recursive && saved.preferences.exact);
        store.save_output(None).unwrap();
        assert!(
            SettingsStore::load(path)
                .snapshot()
                .settings
                .output
                .is_none()
        );
    }
    #[test]
    fn malformed_and_future_files_are_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        for bytes in [
            b"invalid json".to_vec(),
            br#"{"version":99,"preferences":{},"output":null}"#.to_vec(),
            br#"{"version":1,"preferences":{"spec":{"png_speed":0}},"output":null}"#.to_vec(),
        ] {
            std::fs::write(&path, &bytes).unwrap();
            let mut store = SettingsStore::load(path.clone());
            assert!(store.snapshot().warning.is_some());
            assert!(store.save_preferences(Preferences::default()).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
    }
    #[test]
    fn invalid_save_does_not_replace_valid_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut store = SettingsStore::load(path.clone());
        store.save_preferences(Preferences::default()).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let mut prefs = Preferences::default();
        prefs.spec.fit = Some([0, 10]);
        assert!(store.save_preferences(prefs).is_err());
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}
