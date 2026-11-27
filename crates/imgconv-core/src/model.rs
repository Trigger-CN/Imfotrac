use crate::{Format, Spec};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize)]
pub struct Asset {
    pub id: String,
    #[serde(skip)]
    pub path: PathBuf,
    #[serde(skip)]
    pub root: PathBuf,
    #[serde(skip)]
    pub relative: PathBuf,
    pub name: String,
    pub display_path: String,
    pub format: Option<Format>,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub error: Option<String>,
}
#[derive(Default, Serialize, Clone)]
pub struct Scan {
    pub assets: Vec<Asset>,
    pub issues: Vec<String>,
    pub cancelled: bool,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Conflict {
    #[default]
    Rename,
    Skip,
    Overwrite,
}
impl std::str::FromStr for Conflict {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, String> {
        match s {
            "rename" => Ok(Self::Rename),
            "skip" => Ok(Self::Skip),
            "overwrite" => Ok(Self::Overwrite),
            _ => Err("冲突策略必须为 rename、skip、overwrite".into()),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BatchOptions {
    pub spec: Spec,
    pub output: Option<PathBuf>,
    pub conflict: Conflict,
    pub only_if_smaller: bool,
    pub jobs: usize,
    pub memory_limit_mib: u64,
}
impl Default for BatchOptions {
    fn default() -> Self {
        Self {
            spec: Spec::default(),
            output: None,
            conflict: Conflict::Rename,
            only_if_smaller: false,
            jobs: 2,
            memory_limit_mib: 512,
        }
    }
}
#[derive(Clone, Serialize)]
pub struct PlannedJob {
    pub asset: Asset,
    pub output: PathBuf,
    #[serde(skip)]
    pub fingerprint: Option<blake3::Hash>,
    pub skip: bool,
}
#[derive(Clone)]
pub struct Plan {
    pub jobs: Vec<PlannedJob>,
    pub options: BatchOptions,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Succeeded,
    Skipped,
    Failed,
    Cancelled,
}
#[derive(Clone, Serialize)]
pub struct JobResult {
    pub asset_id: String,
    pub status: Status,
    pub output: Option<PathBuf>,
    pub source_bytes: u64,
    pub output_bytes: u64,
    pub elapsed_ms: u64,
    pub message: Option<String>,
}
#[derive(Default, Clone, Serialize)]
pub struct Summary {
    pub total: usize,
    pub succeeded: usize,
    pub skipped: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub source_bytes: u64,
    pub output_bytes: u64,
    pub elapsed_ms: u64,
}
impl Summary {
    pub fn from_results(results: &[JobResult], elapsed_ms: u64) -> Self {
        let mut s = Self {
            total: results.len(),
            elapsed_ms,
            ..Self::default()
        };
        for r in results {
            match r.status {
                Status::Succeeded => {
                    s.succeeded += 1;
                    s.source_bytes += r.source_bytes;
                    s.output_bytes += r.output_bytes;
                }
                Status::Skipped => s.skipped += 1,
                Status::Failed => s.failed += 1,
                Status::Cancelled => s.cancelled += 1,
            }
        }
        s
    }
}
