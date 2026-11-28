use clap::{Args, Parser, Subcommand};
use imgconv_core::{Conflict, Format, PngMode, Spec};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "imfotrac",
    version,
    about = "Imfotrac · 本地批量图片转换工具（无需图形环境）",
    long_about = "Imfotrac — Trigger`s Image Form Transformer Client\n本地批量图片转换工具（无需图形环境）"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}
#[derive(Subcommand)]
pub enum Commands {
    Convert(Convert),
    Capabilities {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        pngquant: Option<PathBuf>,
    },
}
#[derive(Args)]
pub struct Convert {
    #[arg(required = true)]
    pub inputs: Vec<PathBuf>,
    #[arg(long = "to")]
    pub format: Format,
    #[arg(long)]
    pub output: Option<PathBuf>,
    #[arg(long, conflicts_with = "no_recursive")]
    pub recursive: bool,
    #[arg(long)]
    pub no_recursive: bool,
    #[arg(long)]
    pub input_format: Vec<Format>,
    #[arg(long)]
    pub quality: Option<u8>,
    #[arg(long)]
    pub png_mode: Option<PngMode>,
    #[arg(long)]
    pub png_quality: Option<String>,
    #[arg(long)]
    pub png_speed: Option<u8>,
    #[arg(long)]
    pub png_post_optimize: bool,
    #[arg(long, conflicts_with = "quality")]
    pub webp_lossless: bool,
    #[arg(long)]
    pub fit: Option<String>,
    #[arg(long)]
    pub background: Option<String>,
    #[arg(long, default_value = "rename")]
    pub on_conflict: Conflict,
    #[arg(long)]
    pub only_if_smaller: bool,
    #[arg(long, default_value_t = 2)]
    pub jobs: usize,
    #[arg(long, default_value_t = 512)]
    pub memory_limit_mib: u64,
    #[arg(long)]
    pub pngquant: Option<PathBuf>,
    #[arg(long)]
    pub dry_run: bool,
    #[arg(long)]
    pub json: bool,
}
impl Convert {
    pub fn spec(&self) -> Result<Spec, String> {
        if self.format != Format::Png
            && (self.png_mode.is_some()
                || self.png_quality.is_some()
                || self.png_speed.is_some()
                || self.png_post_optimize)
        {
            return Err("PNG 参数只适用于目标 PNG".into());
        }
        if self.format == Format::Png && self.quality.is_some() {
            return Err("PNG 请使用 --png-quality MIN-MAX".into());
        }
        if self.format != Format::Webp && self.webp_lossless {
            return Err("--webp-lossless 只适用于 WebP".into());
        }
        if self.format != Format::Jpeg && self.background.is_some() {
            return Err("--background 只适用于 JPEG".into());
        }
        let png_mode = self.png_mode.unwrap_or_default();
        if png_mode != PngMode::Lossy
            && (self.png_quality.is_some() || self.png_speed.is_some() || self.png_post_optimize)
        {
            return Err("PNG 质量/速度/后优化只适用于 lossy 模式".into());
        }
        let mut spec = Spec {
            format: self.format,
            quality: self.quality.unwrap_or(82),
            png_mode,
            png_speed: self.png_speed.unwrap_or(3),
            png_post_optimize: self.png_post_optimize,
            webp_lossless: self.webp_lossless,
            ..Spec::default()
        };
        if let Some(s) = &self.png_quality {
            let (a, b) = s.split_once('-').ok_or("PNG 质量格式为 MIN-MAX")?;
            spec.png_min = a.parse().map_err(|_| "无效 PNG 最低质量")?;
            spec.png_max = b.parse().map_err(|_| "无效 PNG 最高质量")?;
        }
        if let Some(s) = &self.fit {
            let (w, h) = s.split_once('x').ok_or("尺寸格式为 WIDTHxHEIGHT")?;
            spec.fit = Some([
                w.parse().map_err(|_| "无效宽度")?,
                h.parse().map_err(|_| "无效高度")?,
            ]);
        }
        if let Some(s) = &self.background {
            let hex = s.strip_prefix('#').ok_or("背景色格式为 #RRGGBB")?;
            if hex.len() != 6 || !hex.is_ascii() {
                return Err("背景色格式为 #RRGGBB".into());
            }
            for i in 0..3 {
                spec.background[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                    .map_err(|_| "背景色格式为 #RRGGBB")?;
            }
        }
        spec.validate().map_err(|e| e.to_string())?;
        Ok(spec)
    }
}
