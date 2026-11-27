use crate::{Conflict, Error, Result};
use std::{
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

pub(crate) fn absolute(path: &Path) -> Result<PathBuf> {
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut clean = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                clean.pop();
            }
            _ => clean.push(c),
        }
    }
    if let Ok(canonical) = dunce::canonicalize(&clean) {
        return Ok(canonical);
    }
    for ancestor in clean.ancestors().skip(1) {
        if let Ok(base) = dunce::canonicalize(ancestor) {
            return Ok(base.join(clean.strip_prefix(ancestor).unwrap()));
        }
    }
    Ok(clean)
}
pub(crate) fn check_ancestors(path: &Path) -> Result<()> {
    for ancestor in path.ancestors() {
        if let Ok(meta) = ancestor.symlink_metadata() {
            #[cfg(windows)]
            let linked = {
                use std::os::windows::fs::MetadataExt;
                meta.file_attributes() & 0x400 != 0
            };
            #[cfg(not(windows))]
            let linked = meta.file_type().is_symlink();
            if linked {
                return Err(Error::Input(format!(
                    "输出路径含链接：{}",
                    ancestor.display()
                )));
            }
        }
    }
    Ok(())
}
pub(crate) fn source_collision(path: &Path, sources: &[PathBuf]) -> bool {
    sources
        .iter()
        .any(|source| path == source || same_file::is_same_file(path, source).unwrap_or(false))
}
pub(crate) fn numbered(path: &Path, n: usize) -> PathBuf {
    let mut stem = path.file_stem().unwrap_or_default().to_os_string();
    stem.push(format!("-{n}"));
    let mut result = path.with_file_name(stem);
    if let Some(ext) = path.extension() {
        let mut name = result.file_name().unwrap_or_default().to_os_string();
        name.push(".");
        name.push(ext);
        result.set_file_name(name);
    }
    result
}
pub(crate) fn commit(
    path: &Path,
    bytes: &[u8],
    conflict: Conflict,
    sources: &[PathBuf],
) -> Result<Option<PathBuf>> {
    check_ancestors(path)?;
    if source_collision(path, sources) {
        return Err(Error::Input("禁止覆盖输入文件".into()));
    }
    let parent = path
        .parent()
        .ok_or_else(|| Error::Input("输出路径缺少父目录".into()))?;
    fs::create_dir_all(parent)?;
    let mut temp = tempfile::Builder::new()
        .prefix(".imgconv-")
        .tempfile_in(parent)?;
    temp.write_all(bytes)?;
    temp.flush()?;
    for n in 0.. {
        let target = if n == 0 {
            path.to_owned()
        } else {
            numbered(path, n)
        };
        check_ancestors(&target)?;
        if source_collision(&target, sources) {
            return Err(Error::Input("禁止覆盖输入文件".into()));
        }
        if conflict == Conflict::Overwrite {
            temp.persist(&target).map_err(|e| e.error)?;
            return Ok(Some(target));
        }
        match temp.persist_noclobber(&target) {
            Ok(_) => return Ok(Some(target)),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => {
                if conflict == Conflict::Skip {
                    return Ok(None);
                }
                temp = e.file;
            }
            Err(e) => return Err(e.error.into()),
        }
    }
    unreachable!()
}
