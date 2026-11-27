use crate::{CodecError, Format, Result};
use image::{DynamicImage, ImageDecoder, ImageReader};
use serde::Serialize;
use std::{fs::File, io::BufReader, path::Path};

#[derive(Debug, Clone, Serialize)]
pub struct ImageInfo {
    pub format: Format,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
}

pub fn inspect(path: &Path) -> Result<ImageInfo> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let format = Format::from_image(
        reader
            .format()
            .ok_or_else(|| CodecError::Unsupported("无法识别图片格式".into()))?,
    )?;
    match format {
        Format::Png => {
            let decoder = image::codecs::png::PngDecoder::new(BufReader::new(File::open(path)?))?;
            if decoder.is_apng()? {
                return Err(CodecError::Unsupported("不支持动画 PNG".into()));
            }
        }
        Format::Webp => {
            let decoder = image::codecs::webp::WebPDecoder::new(BufReader::new(File::open(path)?))?;
            if decoder.has_animation() {
                return Err(CodecError::Unsupported("不支持动画 WebP".into()));
            }
        }
        Format::Jpeg => {}
    }
    let (width, height) = reader.into_dimensions()?;
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > 100_000_000 {
        return Err(CodecError::Unsupported("图片超过 100 MP 像素限制".into()));
    }
    Ok(ImageInfo {
        format,
        width,
        height,
        bytes: path.metadata()?.len(),
    })
}

pub fn decode(path: &Path) -> Result<DynamicImage> {
    let info = inspect(path)?;
    match info.format {
        Format::Png => {
            let decoder = image::codecs::png::PngDecoder::new(BufReader::new(File::open(path)?))?;
            if decoder.is_apng()? {
                return Err(CodecError::Unsupported("首版不支持动画 PNG".into()));
            }
            if decoder
                .gamma_value()?
                .is_some_and(|g| (g - 0.45455).abs() > 0.00002)
            {
                return Err(CodecError::Unsupported(
                    "非 sRGB PNG gamma 转换尚未实现，请使用原文件无损优化".into(),
                ));
            }
        }
        Format::Webp => {
            let decoder = image::codecs::webp::WebPDecoder::new(BufReader::new(File::open(path)?))?;
            if decoder.has_animation() {
                return Err(CodecError::Unsupported("首版不支持动画 WebP".into()));
            }
        }
        Format::Jpeg => {}
    }
    let mut reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(1024 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    if decoder.color_type().bits_per_pixel() / decoder.color_type().channel_count() as u16 > 8 {
        return Err(CodecError::Unsupported(
            "通用转换暂不支持高位深图片，请使用 PNG 无损优化".into(),
        ));
    }
    if decoder.icc_profile()?.is_some() {
        return Err(CodecError::Unsupported(
            "ICC 色彩转换尚未接入，拒绝静默丢失颜色配置；PNG 可使用原文件无损优化".into(),
        ));
    }
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}
