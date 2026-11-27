use crate::output::{absolute, check_ancestors, numbered, source_collision};
use crate::{Asset, BatchOptions, Conflict, Error, Plan, PlannedJob, Result};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    path::Path,
};

pub(crate) fn fingerprint(path: &Path) -> Result<blake3::Hash> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; 65536];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize())
}
fn key(path: &Path) -> std::ffi::OsString {
    if cfg!(windows) {
        path.to_string_lossy().to_lowercase().into()
    } else {
        path.as_os_str().to_owned()
    }
}
pub fn create_plan(assets: &[Asset], options: BatchOptions) -> Result<Plan> {
    options.spec.validate()?;
    if assets.is_empty() {
        return Err(Error::Input("没有可转换的图片".into()));
    }
    if options.jobs == 0 || options.memory_limit_mib == 0 {
        return Err(Error::Input("并发和内存预算必须大于 0".into()));
    }
    let output = options.output.as_deref().map(absolute).transpose()?;
    if let Some(output) = &output {
        check_ancestors(output)?;
        if assets.iter().any(|a| a.root.starts_with(output)) {
            return Err(Error::Input("输出目录不能等于输入根或是其祖先".into()));
        }
    }
    let sources: Vec<_> = assets.iter().map(|a| a.path.clone()).collect();
    let mut roots = Vec::new();
    for a in assets {
        if !roots.contains(&a.root) {
            roots.push(a.root.clone());
        }
    }
    let mut names = HashSet::new();
    let mut namespaces = HashMap::new();
    for root in &roots {
        let base = root.file_name().unwrap_or_default().to_string_lossy();
        let mut name = base.to_string();
        let mut n = 1;
        while !names.insert(name.to_lowercase()) {
            n += 1;
            name = format!("{base}-{n}");
        }
        namespaces.insert(root.clone(), name);
    }
    let mut reserved = HashSet::new();
    let mut jobs = Vec::new();
    for asset in assets {
        if output.as_ref().is_some_and(|o| asset.path.starts_with(o)) {
            continue;
        }
        if options.only_if_smaller
            && (asset.format != Some(options.spec.format) || options.spec.fit.is_some())
        {
            return Err(Error::Input(
                "only-if-smaller 只支持同格式且没有尺寸变换的任务".into(),
            ));
        }
        let root = match &output {
            Some(o) if roots.len() > 1 => o.join(&namespaces[&asset.root]),
            Some(o) => o.clone(),
            None => asset.root.join("converted"),
        };
        let mut destination = root
            .join(&asset.relative)
            .with_extension(options.spec.format.extension());
        check_ancestors(&destination)?;
        if source_collision(&destination, &sources) {
            return Err(Error::Input("目标指向输入文件".into()));
        }
        let original = destination.clone();
        let mut skip = false;
        for n in 0.. {
            if n > 0 {
                destination = numbered(&original, n);
            }
            let duplicate = reserved.contains(&key(&destination));
            if duplicate || destination.exists() {
                match options.conflict {
                    Conflict::Rename => continue,
                    Conflict::Skip => skip = true,
                    Conflict::Overwrite if duplicate => {
                        return Err(Error::Input("覆盖模式不允许多个输入指向相同目标".into()));
                    }
                    Conflict::Overwrite => {}
                }
            }
            reserved.insert(key(&destination));
            break;
        }
        jobs.push(PlannedJob {
            asset: asset.clone(),
            output: destination,
            fingerprint: if asset.error.is_none() {
                Some(fingerprint(&asset.path)?)
            } else {
                None
            },
            skip,
        });
    }
    if jobs.is_empty() {
        return Err(Error::Input("排除输出目录后没有图片".into()));
    }
    Ok(Plan { jobs, options })
}
