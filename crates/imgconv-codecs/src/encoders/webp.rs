use crate::{CodecError, Result, Spec};
use image::DynamicImage;

pub fn encode(image: &DynamicImage, spec: &Spec) -> Result<Vec<u8>> {
    let rgba = image.to_rgba8();
    let encoder = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
    let mut config =
        webp::WebPConfig::new().map_err(|_| CodecError::Encode("WebP 配置初始化失败".into()))?;
    config.lossless = i32::from(spec.webp_lossless);
    config.quality = f32::from(spec.quality);
    config.exact = 1;
    config.thread_level = 0;
    encoder
        .encode_advanced(&config)
        .map(|data| data.to_vec())
        .map_err(|e| CodecError::Encode(format!("{e:?}")))
}
