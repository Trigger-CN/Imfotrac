use crate::{
    Engines, Error, Format, JobResult, Plan, PlannedJob, PngMode, Result, Status, Summary,
};
use crate::{output, plan::fingerprint};
use rayon::prelude::*;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

pub type Cancellation = Arc<AtomicBool>;
pub(crate) fn render(
    path: &std::path::Path,
    spec: &crate::Spec,
    engines: &Engines,
    cancel: &AtomicBool,
) -> Result<Vec<u8>> {
    let info = imgconv_codecs::inspect(path)?;
    if info.format == Format::Png
        && spec.format == Format::Png
        && spec.png_mode == PngMode::Lossless
        && spec.fit.is_none()
    {
        // Probe animation even on the raw optimization path; no frame may be silently dropped.
        let data = std::fs::read(path)?;
        let decoder = image::codecs::png::PngDecoder::new(std::io::Cursor::new(&data))?;
        if decoder.is_apng()? {
            return Err(Error::Input("不支持动画 PNG".into()));
        }
        return Ok(imgconv_codecs::optimize_png(&data)?);
    }
    let mut image = imgconv_codecs::decode(path)?;
    if let Some([w, h]) = spec.fit {
        if image.width() > w || image.height() > h {
            image = image.resize(w, h, image::imageops::FilterType::Lanczos3);
        }
    }
    Ok(imgconv_codecs::encode(&image, spec, engines, cancel)?)
}
impl From<image::ImageError> for Error {
    fn from(e: image::ImageError) -> Self {
        Self::Codec(e.into())
    }
}
fn execute(
    job: &PlannedJob,
    plan: &Plan,
    engines: &Engines,
    cancel: &AtomicBool,
    sources: &[PathBuf],
) -> JobResult {
    let start = Instant::now();
    let mut result = JobResult {
        asset_id: job.asset.id.clone(),
        status: Status::Failed,
        output: None,
        source_bytes: job.asset.bytes,
        output_bytes: 0,
        elapsed_ms: 0,
        message: None,
    };
    let work = || -> Result<(Status, Option<PathBuf>, u64, Option<String>)> {
        if cancel.load(Ordering::Relaxed) {
            return Ok((Status::Cancelled, None, 0, None));
        }
        if job.skip {
            return Ok((Status::Skipped, None, 0, Some("目标已存在".into())));
        }
        if let Some(error) = &job.asset.error {
            return Err(Error::Input(error.clone()));
        }
        if Some(fingerprint(&job.asset.path)?) != job.fingerprint {
            return Err(Error::Input("源文件已变化".into()));
        }
        let bytes = match render(&job.asset.path, &plan.options.spec, engines, cancel) {
            Err(Error::Codec(imgconv_codecs::CodecError::QualityNotMet)) => {
                return Ok((Status::Skipped, None, 0, Some("quality_not_met".into())));
            }
            Err(Error::Codec(imgconv_codecs::CodecError::Cancelled)) => {
                return Ok((Status::Cancelled, None, 0, None));
            }
            other => other?,
        };
        if cancel.load(Ordering::Relaxed) {
            return Ok((Status::Cancelled, None, 0, None));
        }
        let (width, height) = image::ImageReader::new(std::io::Cursor::new(&bytes))
            .with_guessed_format()?
            .into_dimensions()?;
        if width == 0 || height == 0 {
            return Err(Error::Input("编码结果无效".into()));
        }
        if Some(fingerprint(&job.asset.path)?) != job.fingerprint {
            return Err(Error::Input("处理过程中源文件变化".into()));
        }
        if plan.options.only_if_smaller && bytes.len() as u64 >= job.asset.bytes {
            return Ok((Status::Skipped, None, 0, Some("结果未更小".into())));
        }
        let destination = output::commit(&job.output, &bytes, plan.options.conflict, sources)?;
        Ok((
            if destination.is_some() {
                Status::Succeeded
            } else {
                Status::Skipped
            },
            destination,
            bytes.len() as u64,
            None,
        ))
    };
    match work() {
        Ok((status, path, size, message)) => {
            result.status = status;
            result.output = path;
            result.output_bytes = size;
            result.message = message;
        }
        Err(e) => result.message = Some(e.to_string()),
    }
    result.elapsed_ms = start.elapsed().as_millis() as u64;
    result
}
pub fn run(
    plan: &Plan,
    engines: &Engines,
    cancel: &AtomicBool,
    on_result: impl Fn(&JobResult) + Sync,
) -> Result<Summary> {
    engines.validate(&plan.options.spec)?;
    let start = Instant::now();
    let max_job = plan
        .jobs
        .iter()
        .map(|j| u64::from(j.asset.width) * u64::from(j.asset.height) * 24 + 16 * 1024 * 1024)
        .max()
        .unwrap_or(1);
    let budget = plan.options.memory_limit_mib.saturating_mul(1024 * 1024);
    let threads = plan
        .options
        .jobs
        .min(
            std::thread::available_parallelism()
                .map(usize::from)
                .unwrap_or(1),
        )
        .min((budget / max_job).max(1) as usize)
        .max(1);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .map_err(|e| Error::Input(e.to_string()))?;
    let sources: Vec<_> = plan.jobs.iter().map(|j| j.asset.path.clone()).collect();
    let results = pool.install(|| {
        plan.jobs
            .par_iter()
            .map(|job| {
                let estimated = u64::from(job.asset.width) * u64::from(job.asset.height) * 24
                    + 16 * 1024 * 1024;
                let r = if estimated > budget {
                    JobResult {
                        asset_id: job.asset.id.clone(),
                        status: Status::Failed,
                        output: None,
                        source_bytes: job.asset.bytes,
                        output_bytes: 0,
                        elapsed_ms: 0,
                        message: Some("resource_limit: 单图超出内存预算".into()),
                    }
                } else {
                    execute(job, plan, engines, cancel, &sources)
                };
                on_result(&r);
                r
            })
            .collect::<Vec<_>>()
    });
    Ok(Summary::from_results(
        &results,
        start.elapsed().as_millis() as u64,
    ))
}
