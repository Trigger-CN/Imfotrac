use crate::{CodecError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Png,
    Jpeg,
    Webp,
}
impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }
    pub fn from_image(value: image::ImageFormat) -> Result<Self> {
        match value {
            image::ImageFormat::Png => Ok(Self::Png),
            image::ImageFormat::Jpeg => Ok(Self::Jpeg),
            image::ImageFormat::WebP => Ok(Self::Webp),
            _ => Err(CodecError::Unsupported("仅支持 PNG / JPEG / WebP".into())),
        }
    }
}
impl std::str::FromStr for Format {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, String> {
        match s {
            "png" => Ok(Self::Png),
            "jpeg" | "jpg" => Ok(Self::Jpeg),
            "webp" => Ok(Self::Webp),
            _ => Err("格式必须为 png、jpeg 或 webp".into()),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PngMode {
    Standard,
    #[default]
    Lossless,
    Lossy,
}
impl std::str::FromStr for PngMode {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, String> {
        match s {
            "standard" => Ok(Self::Standard),
            "lossless" => Ok(Self::Lossless),
            "lossy" => Ok(Self::Lossy),
            _ => Err("PNG 模式必须为 standard、lossless 或 lossy".into()),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Spec {
    pub format: Format,
    pub quality: u8,
    pub png_mode: PngMode,
    pub png_min: u8,
    pub png_max: u8,
    pub png_speed: u8,
    pub png_post_optimize: bool,
    pub webp_lossless: bool,
    pub fit: Option<[u32; 2]>,
    pub background: [u8; 3],
}
impl Default for Spec {
    fn default() -> Self {
        Self {
            format: Format::Webp,
            quality: 82,
            png_mode: PngMode::Lossless,
            png_min: 65,
            png_max: 85,
            png_speed: 3,
            png_post_optimize: false,
            webp_lossless: false,
            fit: None,
            background: [255; 3],
        }
    }
}
impl Spec {
    pub fn validate(&self) -> Result<()> {
        if self.quality > 100
            || self.png_max > 100
            || self.png_min > self.png_max
            || !(1..=10).contains(&self.png_speed)
        {
            return Err(CodecError::Invalid(
                "质量必须在 0..100 内，PNG min ≤ max，速度为 1..10".into(),
            ));
        }
        if self.fit.is_some_and(|[w, h]| w == 0 || h == 0) {
            return Err(CodecError::Invalid("尺寸必须为正整数".into()));
        }
        Ok(())
    }
}
