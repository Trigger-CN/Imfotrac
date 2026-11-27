use crate::{CodecError, Format, PngMode, Result, Spec};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Default)]
pub struct Engines {
    pub pngquant: Option<PathBuf>,
}
#[derive(Serialize)]
pub struct Capability {
    pub format: &'static str,
    pub engine: &'static str,
    pub available: bool,
    pub reason: Option<String>,
}
impl Engines {
    pub fn discover(resource_dir: Option<&Path>) -> Self {
        let name = if cfg!(windows) {
            "pngquant.exe"
        } else {
            "pngquant"
        };
        let mut candidates = Vec::new();
        if let Some(dir) = resource_dir {
            candidates.push(dir.join(name));
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("codecs").join(name));
            }
        }
        Self {
            pngquant: candidates.into_iter().find(|p| p.is_file()),
        }
    }
    pub fn capabilities(&self) -> Vec<Capability> {
        vec![
            Capability {
                format: "png",
                engine: "image + oxipng",
                available: true,
                reason: None,
            },
            Capability {
                format: "png-lossy",
                engine: "pngquant",
                available: self.pngquant.is_some(),
                reason: self
                    .pngquant
                    .is_none()
                    .then(|| "请将 pngquant 放入可执行文件旁 codecs/ 或指定工具路径".into()),
            },
            Capability {
                format: "jpeg",
                engine: "libjpeg-turbo",
                available: true,
                reason: None,
            },
            Capability {
                format: "webp",
                engine: "libwebp",
                available: true,
                reason: None,
            },
        ]
    }
    pub fn validate(&self, spec: &Spec) -> Result<()> {
        spec.validate()?;
        if spec.format == Format::Png
            && spec.png_mode == PngMode::Lossy
            && self.pngquant.as_ref().is_none_or(|p| !p.is_file())
        {
            return Err(CodecError::Unavailable("pngquant".into()));
        }
        Ok(())
    }
}
