mod jpeg;
mod png;
mod webp;

use crate::{Engines, Format, Result, Spec};
use image::DynamicImage;
pub use png::optimize_png;
use std::sync::atomic::AtomicBool;

pub fn encode(
    image: &DynamicImage,
    spec: &Spec,
    engines: &Engines,
    cancel: &AtomicBool,
) -> Result<Vec<u8>> {
    engines.validate(spec)?;
    match spec.format {
        Format::Png => png::encode(image, spec, engines, cancel),
        Format::Jpeg => jpeg::encode(image, spec),
        Format::Webp => webp::encode(image, spec),
    }
}
