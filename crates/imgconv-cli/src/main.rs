mod args;
mod report;

use args::{Cli, Commands};
use clap::Parser;
use imgconv_core::{BatchOptions, Engines};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

fn main() {
    std::process::exit(execute());
}
fn execute() -> i32 {
    let cli = Cli::parse();
    let cancel = Arc::new(AtomicBool::new(false));
    let signal = cancel.clone();
    if let Err(e) = ctrlc::set_handler(move || {
        signal.store(true, Ordering::Relaxed);
    }) {
        eprintln!("无法安装中断处理：{e}");
        return 3;
    }
    match cli.command {
        Commands::Capabilities { json, pngquant } => {
            let mut engines = Engines::discover(None);
            if pngquant.is_some() {
                engines.pngquant = pngquant;
            }
            if json {
                println!(
                    "{}",
                    serde_json::json!({"schema_version":1,"capabilities":engines.capabilities()})
                );
            } else {
                for c in engines.capabilities() {
                    println!(
                        "{}\t{}\t{}",
                        c.format,
                        c.engine,
                        if c.available {
                            "available"
                        } else {
                            "unavailable"
                        }
                    );
                }
            }
            0
        }
        Commands::Convert(args) => {
            let reporter = report::Reporter::new(args.json);
            let spec = match args.spec() {
                Ok(s) => s,
                Err(e) => {
                    reporter.error(&e);
                    return 2;
                }
            };
            let mut engines = Engines::discover(None);
            if args.pngquant.is_some() {
                engines.pngquant = args.pngquant.clone();
            }
            if let Err(e) = engines.validate(&spec) {
                reporter.error(&e.to_string());
                return 3;
            }
            let output = args
                .output
                .as_ref()
                .and_then(|p| std::path::absolute(p).ok());
            let mut scan = match imgconv_core::scan(
                &args.inputs,
                !args.no_recursive,
                output.as_deref(),
                &cancel,
                |_| {},
            ) {
                Ok(s) => s,
                Err(e) => {
                    reporter.error(&e.to_string());
                    return 2;
                }
            };
            if !args.input_format.is_empty() {
                scan.assets
                    .retain(|a| a.format.is_none_or(|f| args.input_format.contains(&f)));
            }
            for issue in &scan.issues {
                reporter.diagnostic(issue);
            }
            if scan.cancelled {
                reporter.error("已取消扫描");
                return 130;
            }
            let options = BatchOptions {
                spec,
                output: args.output.clone(),
                conflict: args.on_conflict,
                only_if_smaller: args.only_if_smaller,
                jobs: args.jobs,
                memory_limit_mib: args.memory_limit_mib,
            };
            let plan = match imgconv_core::create_plan(&scan.assets, options) {
                Ok(p) => p,
                Err(e) => {
                    reporter.error(&e.to_string());
                    return 2;
                }
            };
            if args.dry_run {
                for job in &plan.jobs {
                    reporter.plan(job);
                }
                let failed = plan.jobs.iter().filter(|j| j.asset.error.is_some()).count();
                reporter.dry_summary(plan.jobs.len(), failed, scan.issues.len());
                return i32::from(failed > 0 || !scan.issues.is_empty());
            }
            reporter.started(plan.jobs.len());
            let summary = match imgconv_core::run(&plan, &engines, &cancel, |r| reporter.item(r)) {
                Ok(s) => s,
                Err(e) => {
                    reporter.error(&e.to_string());
                    return 3;
                }
            };
            reporter.summary(&summary, scan.issues.len());
            if cancel.load(Ordering::Relaxed) || summary.cancelled > 0 {
                130
            } else {
                i32::from(summary.failed > 0 || !scan.issues.is_empty())
            }
        }
    }
}
