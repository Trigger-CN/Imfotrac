use crate::{Engines, Error, Format, PngMode, Result, Spec, runner::render};
use image::{DynamicImage, ImageEncoder};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

const QUICK_EDGE: u32 = 1200;
const DIRECT_DISPLAY_BYTES: u64 = 100 * 1024;

#[derive(Serialize)]
pub struct Preview {
    #[serde(skip)]
    pub original: Vec<u8>,
    #[serde(skip)]
    pub converted: Vec<u8>,
    pub original_mime: &'static str,
    pub converted_mime: &'static str,
    pub output_bytes: Option<u64>,
    pub width: u32,
    pub height: u32,
    pub exact: bool,
}

struct SourceProxy {
    path: PathBuf,
    fingerprint: blake3::Hash,
    image: DynamicImage,
    display: Vec<u8>,
    display_mime: &'static str,
    width: u32,
    height: u32,
}

// Keep only the active source; small files retain pixels within the preview memory budget.
#[derive(Default)]
pub struct PreviewCache {
    source: Option<SourceProxy>,
}

fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        return Err(Error::Codec(imgconv_codecs::CodecError::Cancelled));
    }
    Ok(())
}

fn display_png(image: &DynamicImage) -> Result<Vec<u8>> {
    let rgba = image.to_rgba8();
    let mut data = Vec::new();
    image::codecs::png::PngEncoder::new_with_quality(
        &mut data,
        image::codecs::png::CompressionType::Fast,
        image::codecs::png::FilterType::Adaptive,
    )
    .write_image(
        rgba.as_raw(),
        rgba.width(),
        rgba.height(),
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(data)
}

fn mime(format: Format) -> &'static str {
    match format {
        Format::Png => "image/png",
        Format::Jpeg => "image/jpeg",
        Format::Webp => "image/webp",
    }
}

fn encoded_display(bytes: Vec<u8>, format: Format, edge: u32) -> Result<(Vec<u8>, &'static str)> {
    if (bytes.len() as u64) < DIRECT_DISPLAY_BYTES {
        return Ok((bytes, mime(format)));
    }
    let image = image::load_from_memory(&bytes)?;
    Ok((display_png(&image.thumbnail(edge, edge))?, "image/png"))
}

fn inspect_budget(path: &Path) -> Result<imgconv_codecs::ImageInfo> {
    let info = imgconv_codecs::inspect(path)?;
    if u64::from(info.width) * u64::from(info.height) * 32 > 512 * 1024 * 1024 {
        return Err(Error::Input(
            "预览超过 512 MiB 工作内存预算，请使用 CLI 调整内存预算后导出".into(),
        ));
    }
    Ok(info)
}

impl PreviewCache {
    pub fn preview(
        &mut self,
        path: &Path,
        spec: &Spec,
        engines: &Engines,
        exact: bool,
        cancel: &AtomicBool,
    ) -> Result<Preview> {
        check_cancel(cancel)?;
        engines.validate(spec)?;
        let before = crate::plan::fingerprint(path)?;
        check_cancel(cancel)?;
        let result = if exact {
            let info = inspect_budget(path)?;
            let original = imgconv_codecs::decode(path)?;
            check_cancel(cancel)?;
            let bytes = render(path, spec, engines, cancel)?;
            check_cancel(cancel)?;
            let (width, height) = image::ImageReader::new(std::io::Cursor::new(&bytes))
                .with_guessed_format()?
                .into_dimensions()?;
            let output_bytes = bytes.len() as u64;
            let (original, original_mime) = if info.bytes < DIRECT_DISPLAY_BYTES {
                (std::fs::read(path)?, mime(info.format))
            } else {
                (display_png(&original.thumbnail(2400, 2400))?, "image/png")
            };
            let (converted, converted_mime) = encoded_display(bytes, spec.format, 2400)?;
            Preview {
                original,
                original_mime,
                converted,
                converted_mime,
                output_bytes: Some(output_bytes),
                width,
                height,
                exact: true,
            }
        } else {
            if !self
                .source
                .as_ref()
                .is_some_and(|s| s.path == path && s.fingerprint == before)
            {
                self.source = None;
                let info = inspect_budget(path)?;
                let original = imgconv_codecs::decode(path)?;
                check_cancel(cancel)?;
                let (width, height) = (original.width(), original.height());
                let (image, display, display_mime) = if info.bytes < DIRECT_DISPLAY_BYTES {
                    (original, std::fs::read(path)?, mime(info.format))
                } else {
                    let image = original.thumbnail(QUICK_EDGE, QUICK_EDGE);
                    let display = display_png(&image)?;
                    (image, display, "image/png")
                };
                self.source = Some(SourceProxy {
                    path: path.into(),
                    fingerprint: before,
                    image,
                    display,
                    display_mime,
                    width,
                    height,
                });
            }
            let source = self.source.as_ref().unwrap();
            check_cancel(cancel)?;
            let fitted;
            let image = if let Some([w, h]) = spec.fit {
                let ratio = (w as f64 / source.width as f64)
                    .min(h as f64 / source.height as f64)
                    .min(1.0);
                let width = ((source.width as f64 * ratio).round() as u32).max(1);
                let height = ((source.height as f64 * ratio).round() as u32).max(1);
                fitted = source.image.thumbnail(width, height);
                &fitted
            } else {
                &source.image
            };
            // Lossless PNG optimization changes bytes, not pixels. Only exact mode needs it.
            let (converted, converted_mime) =
                if spec.format == Format::Png && spec.png_mode != PngMode::Lossy {
                    (display_png(image)?, "image/png")
                } else {
                    let mut quick_spec = spec.clone();
                    quick_spec.png_post_optimize = false;
                    let bytes = imgconv_codecs::encode(image, &quick_spec, engines, cancel)?;
                    check_cancel(cancel)?;
                    encoded_display(bytes, spec.format, QUICK_EDGE)?
                };
            Preview {
                original: source.display.clone(),
                original_mime: source.display_mime,
                converted_mime,
                converted,
                output_bytes: None,
                width: image.width(),
                height: image.height(),
                exact: false,
            }
        };
        check_cancel(cancel)?;
        if crate::plan::fingerprint(path)? != before {
            self.source = None;
            return Err(Error::Input("生成预览时源文件已变化".into()));
        }
        Ok(result)
    }
}

pub fn preview(
    path: &Path,
    spec: &Spec,
    engines: &Engines,
    exact: bool,
    cancel: &AtomicBool,
) -> Result<Preview> {
    PreviewCache::default().preview(path, spec, engines, exact, cancel)
}
