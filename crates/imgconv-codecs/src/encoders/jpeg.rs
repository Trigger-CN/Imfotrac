use crate::{CodecError, Result, Spec};
use image::{DynamicImage, RgbImage};

pub fn encode(image: &DynamicImage, spec: &Spec) -> Result<Vec<u8>> {
    let rgba = image.to_rgba8();
    let rgb = RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let p = rgba.get_pixel(x, y).0;
        let a = u32::from(p[3]);
        image::Rgb(std::array::from_fn(|i| {
            ((u32::from(p[i]) * a + u32::from(spec.background[i]) * (255 - a) + 127) / 255) as u8
        }))
    });
    let image = turbojpeg::Image {
        pixels: rgb.as_raw().as_slice(),
        width: rgb.width() as usize,
        pitch: rgb.width() as usize * 3,
        height: rgb.height() as usize,
        format: turbojpeg::PixelFormat::RGB,
    };
    turbojpeg::compress(
        image,
        i32::from(spec.quality.max(1)),
        turbojpeg::Subsamp::Sub2x2,
    )
    .map(|data| data.to_vec())
    .map_err(|e| CodecError::Encode(e.to_string()))
}
