use imgconv_core::{JobResult, PlannedJob, Summary};
use serde_json::{Value, json};
use std::sync::Mutex;

pub struct Reporter {
    json: bool,
    sequence: Mutex<u64>,
}
impl Reporter {
    pub fn new(json: bool) -> Self {
        Self {
            json,
            sequence: Mutex::new(0),
        }
    }
    fn event(&self, kind: &str, data: Value) {
        let mut n = self.sequence.lock().unwrap();
        *n += 1;
        println!(
            "{}",
            json!({"schema_version":1,"type":kind,"sequence":*n,"data":data})
        );
    }
    pub fn diagnostic(&self, message: &str) {
        if self.json {
            self.event("diagnostic", json!({"code":"diagnostic","message":message}));
        }
        eprintln!("{message}");
    }
    pub fn error(&self, message: &str) {
        self.diagnostic(message);
        if self.json {
            self.event("summary", json!({"error":message,"executed":false}));
        }
    }
    pub fn started(&self, total: usize) {
        if self.json {
            self.event("batch_started", json!({"total":total}));
        }
    }
    pub fn item(&self, result: &JobResult) {
        if self.json {
            self.event("item_result", json!(result));
        } else {
            println!(
                "{:?}\t{}\t{}",
                result.status,
                result
                    .output
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| result.asset_id[..8].into()),
                result.message.as_deref().unwrap_or("")
            );
        }
    }
    pub fn plan(&self, job: &PlannedJob) {
        if self.json {
            self.event("plan_item", json!(job));
        } else {
            println!(
                "{} -> {}{}",
                job.asset.display_path,
                job.output.display(),
                if job.skip { " [skip]" } else { "" }
            );
        }
    }
    pub fn dry_summary(&self, total: usize, failed: usize, issues: usize) {
        if self.json {
            self.event("summary",json!({"dry_run":true,"executed":false,"total":total,"failed":failed,"scan_issues":issues}));
        } else {
            println!("预演：{total} 项，{failed} 个无效项，{issues} 个扫描问题（未编码）");
        }
    }
    pub fn summary(&self, s: &Summary, issues: usize) {
        if self.json {
            self.event(
                "summary",
                json!({"dry_run":false,"executed":true,"result":s,"scan_issues":issues}),
            );
        } else {
            println!(
                "完成：成功 {} / 跳过 {} / 失败 {} / 取消 {}；扫描问题 {}；{} ms",
                s.succeeded, s.skipped, s.failed, s.cancelled, issues, s.elapsed_ms
            );
        }
    }
}
