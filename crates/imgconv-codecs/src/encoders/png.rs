use crate::{CodecError, Engines, PngMode, Result, Spec};
use image::DynamicImage;
use std::{
    io::Cursor,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

pub fn optimize_png(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut options = oxipng::Options::from_preset(2);
    options.strip = oxipng::StripChunks::Safe;
    oxipng::optimize_from_memory(bytes, &options).map_err(|e| CodecError::Encode(e.to_string()))
}
pub fn encode(
    image: &DynamicImage,
    spec: &Spec,
    engines: &Engines,
    cancel: &AtomicBool,
) -> Result<Vec<u8>> {
    let mut data = Cursor::new(Vec::new());
    image.write_to(&mut data, image::ImageFormat::Png)?;
    let data = data.into_inner();
    match spec.png_mode {
        PngMode::Standard => Ok(data),
        PngMode::Lossless => optimize_png(&data),
        PngMode::Lossy => {
            let directory = tempfile::tempdir()?;
            let input = directory.path().join("input.png");
            let output = directory.path().join("output.png");
            std::fs::write(&input, data)?;
            let mut command = Command::new(
                engines
                    .pngquant
                    .as_ref()
                    .ok_or_else(|| CodecError::Unavailable("pngquant".into()))?,
            );
            command
                .args([
                    "--quality",
                    &format!("{}-{}", spec.png_min, spec.png_max),
                    "--speed",
                    &spec.png_speed.to_string(),
                    "--output",
                ])
                .arg(&output)
                .arg("--")
                .arg(&input)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x08000000);
            }
            let mut child = command.spawn()?;
            let status = loop {
                if cancel.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(CodecError::Cancelled);
                }
                if let Some(status) = child.try_wait()? {
                    break status;
                }
                thread::sleep(Duration::from_millis(30));
            };
            if status.code() == Some(99) {
                return Err(CodecError::QualityNotMet);
            }
            if !status.success() {
                return Err(CodecError::Encode(format!("pngquant 退出状态 {status}")));
            }
            let bytes = std::fs::read(output)?;
            if spec.png_post_optimize {
                optimize_png(&bytes)
            } else {
                Ok(bytes)
            }
        }
    }
}
