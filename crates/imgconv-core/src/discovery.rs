use crate::{Asset, Error, Result, Scan};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use walkdir::WalkDir;

fn linked(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return path
            .symlink_metadata()
            .is_ok_and(|m| m.file_attributes() & 0x400 != 0);
    }
    #[cfg(not(windows))]
    {
        path.symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
    }
}
pub fn scan(
    inputs: &[PathBuf],
    recursive: bool,
    exclude: Option<&Path>,
    cancel: &AtomicBool,
    mut on_asset: impl FnMut(&Asset),
) -> Result<Scan> {
    let mut scan = Scan::default();
    let mut seen = HashSet::new();
    for input in inputs {
        if linked(input) {
            return Err(Error::Input(format!("不跟随链接：{}", input.display())));
        }
        let input = dunce::canonicalize(input)
            .map_err(|e| Error::Input(format!("{}: {e}", input.display())))?;
        let root = if input.is_dir() {
            input.clone()
        } else {
            input.parent().unwrap().to_owned()
        };
        let walker = WalkDir::new(&input)
            .max_depth(if input.is_file() {
                0
            } else if recursive {
                usize::MAX
            } else {
                1
            })
            .follow_links(false)
            .sort_by_file_name();
        for entry in walker.into_iter().filter_entry(|entry| {
            entry.depth() == 0
                || (!linked(entry.path())
                    && entry.file_name() != "converted"
                    && exclude.is_none_or(|p| !entry.path().starts_with(p)))
        }) {
            if cancel.load(Ordering::Relaxed) {
                scan.cancelled = true;
                return Ok(scan);
            }
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    scan.issues.push(e.to_string());
                    continue;
                }
            };
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path().to_owned();
            let ext = path
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !input.is_file() && !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
                continue;
            }
            if !seen.insert(path.clone()) {
                continue;
            }
            let info = imgconv_codecs::inspect(&path);
            let mut asset = Asset {
                id: blake3::hash(path.as_os_str().as_encoded_bytes())
                    .to_hex()
                    .to_string(),
                relative: path.strip_prefix(&root).unwrap_or(&path).to_owned(),
                name: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                display_path: path.to_string_lossy().into_owned(),
                path,
                root: root.clone(),
                format: None,
                width: 0,
                height: 0,
                bytes: 0,
                error: None,
            };
            match info {
                Ok(info) => {
                    asset.format = Some(info.format);
                    asset.width = info.width;
                    asset.height = info.height;
                    asset.bytes = info.bytes;
                }
                Err(e) => asset.error = Some(e.to_string()),
            }
            on_asset(&asset);
            scan.assets.push(asset);
        }
    }
    Ok(scan)
}
