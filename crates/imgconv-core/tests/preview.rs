use imgconv_core::{Engines, Format, PngMode, PreviewCache, Spec, preview};
use std::{sync::atomic::AtomicBool, time::Instant};

#[test]
#[ignore = "manual preview timing; no machine-dependent timing assertions"]
fn preview_timing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("photo.png");
    image::RgbImage::from_fn(2400, 1600, |x, y| {
        image::Rgb([
            (x.wrapping_mul(17) ^ y) as u8,
            (y * 7) as u8,
            (x + y * 3) as u8,
        ])
    })
    .save(&path)
    .unwrap();
    for format in [Format::Webp, Format::Png] {
        let spec = Spec {
            format,
            png_mode: PngMode::Lossless,
            ..Spec::default()
        };
        let start = Instant::now();
        let mut cache = PreviewCache::default();
        for _ in 0..3 {
            cache
                .preview(
                    &path,
                    &spec,
                    &Engines::default(),
                    false,
                    &AtomicBool::new(false),
                )
                .unwrap();
        }
        println!("{format:?}: three quick previews {:?}", start.elapsed());
    }
}

// PNG decoders allow trailing bytes after IEND; pad fixtures to exercise the file-size boundary.
fn pad_to(path: &std::path::Path, length: usize) {
    let mut data = std::fs::read(path).unwrap();
    assert!(data.len() < length);
    data.resize(length, 0);
    std::fs::write(path, data).unwrap();
}

#[test]
fn quick_proxy_is_bounded_and_cache_is_invalidated_by_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("source.png");
    image::RgbaImage::from_pixel(2400, 1600, image::Rgba([255, 0, 0, 128]))
        .save(&path)
        .unwrap();
    pad_to(&path, 100 * 1024);
    let spec = Spec {
        format: Format::Png,
        png_mode: PngMode::Lossless,
        ..Spec::default()
    };
    let mut cache = PreviewCache::default();
    let cancel = AtomicBool::new(false);
    let first = cache
        .preview(&path, &spec, &Engines::default(), false, &cancel)
        .unwrap();
    assert_eq!((first.width, first.height), (1200, 800));
    assert_eq!(
        image::load_from_memory(&first.original).unwrap().width(),
        1200
    );
    assert_eq!(
        image::load_from_memory(&first.original).unwrap().to_rgba8(),
        image::load_from_memory(&first.converted)
            .unwrap()
            .to_rgba8()
    );
    let repeat = cache
        .preview(&path, &spec, &Engines::default(), false, &cancel)
        .unwrap();
    assert_eq!(repeat.original, first.original);
    image::RgbaImage::from_pixel(2400, 1600, image::Rgba([0, 255, 0, 128]))
        .save(&path)
        .unwrap();
    pad_to(&path, 100 * 1024);
    let changed = cache
        .preview(&path, &spec, &Engines::default(), false, &cancel)
        .unwrap();
    assert_ne!(changed.original, first.original);
    let fitted = cache
        .preview(
            &path,
            &Spec {
                fit: Some([300, 300]),
                ..spec
            },
            &Engines::default(),
            false,
            &cancel,
        )
        .unwrap();
    assert_eq!((fitted.width, fitted.height), (300, 200));
    assert!(fitted.output_bytes.is_none());
}

#[test]
fn cancelled_preview_does_not_read_the_source() {
    assert!(
        preview(
            std::path::Path::new("not-present.png"),
            &Spec::default(),
            &Engines::default(),
            false,
            &AtomicBool::new(true)
        )
        .is_err()
    );
}

#[test]
fn exact_preview_matches_export_bytes_and_final_dimensions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("source.png");
    image::RgbaImage::from_pixel(80, 40, image::Rgba([80, 160, 220, 128]))
        .save(&path)
        .unwrap();
    let spec = Spec {
        format: Format::Png,
        png_mode: PngMode::Lossless,
        fit: Some([20, 20]),
        ..Spec::default()
    };
    let result = preview(
        &path,
        &spec,
        &Engines::default(),
        true,
        &AtomicBool::new(false),
    )
    .unwrap();
    let scan = imgconv_core::scan(&[path], true, None, &AtomicBool::new(false), |_| {}).unwrap();
    let plan = imgconv_core::create_plan(
        &scan.assets,
        imgconv_core::BatchOptions {
            spec,
            ..Default::default()
        },
    )
    .unwrap();
    let summary =
        imgconv_core::run(&plan, &Engines::default(), &AtomicBool::new(false), |_| {}).unwrap();
    assert_eq!(summary.succeeded, 1);
    assert_eq!(
        result.output_bytes,
        Some(std::fs::metadata(&plan.jobs[0].output).unwrap().len())
    );
    assert_eq!((result.width, result.height), (20, 10));
}

#[test]
fn small_sources_are_displayed_without_thumbnailing_in_all_formats() {
    let dir = tempfile::tempdir().unwrap();
    let image = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        1600,
        80,
        image::Rgba([80, 160, 220, 255]),
    ));
    let engines = Engines::default();
    let cancel = AtomicBool::new(false);
    for (format, mime) in [
        (Format::Png, "image/png"),
        (Format::Jpeg, "image/jpeg"),
        (Format::Webp, "image/webp"),
    ] {
        let source_spec = Spec {
            format,
            png_mode: PngMode::Standard,
            ..Spec::default()
        };
        let bytes = imgconv_codecs::encode(&image, &source_spec, &engines, &cancel).unwrap();
        assert!(bytes.len() < 100 * 1024);
        let path = dir.path().join(format!("source.{}", format.extension()));
        std::fs::write(&path, &bytes).unwrap();
        let spec = Spec {
            format: Format::Png,
            png_mode: PngMode::Standard,
            ..Spec::default()
        };
        let mut cache = PreviewCache::default();
        let quick = cache
            .preview(&path, &spec, &engines, false, &cancel)
            .unwrap();
        assert_eq!(quick.original, bytes);
        assert_eq!(quick.original_mime, mime);
        assert_eq!((quick.width, quick.height), (1600, 80));
        assert!(quick.output_bytes.is_none());
        let fitted = cache
            .preview(
                &path,
                &Spec {
                    fit: Some([800, 800]),
                    ..spec.clone()
                },
                &engines,
                false,
                &cancel,
            )
            .unwrap();
        assert_eq!((fitted.width, fitted.height), (800, 40));
        assert_eq!(fitted.original, bytes);
        let exact = cache
            .preview(&path, &spec, &engines, true, &cancel)
            .unwrap();
        assert_eq!(exact.original, bytes);
        assert_eq!(exact.original_mime, mime);
        assert_eq!(exact.output_bytes, Some(exact.converted.len() as u64));
    }
}

#[test]
fn hundred_kib_boundary_is_strict_and_invalidates_cached_source() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("boundary.png");
    image::RgbaImage::from_pixel(1600, 80, image::Rgba([10, 20, 30, 255]))
        .save(&path)
        .unwrap();
    pad_to(&path, 100 * 1024 - 1);
    let spec = Spec {
        format: Format::Png,
        png_mode: PngMode::Standard,
        ..Spec::default()
    };
    let mut cache = PreviewCache::default();
    let cancel = AtomicBool::new(false);
    let direct = cache
        .preview(&path, &spec, &Engines::default(), false, &cancel)
        .unwrap();
    assert_eq!(direct.original, std::fs::read(&path).unwrap());
    assert_eq!((direct.width, direct.height), (1600, 80));
    pad_to(&path, 100 * 1024);
    let thumbnail = cache
        .preview(&path, &spec, &Engines::default(), false, &cancel)
        .unwrap();
    assert_eq!((thumbnail.width, thumbnail.height), (1200, 60));
    assert_ne!(thumbnail.original, std::fs::read(&path).unwrap());
}

#[test]
fn small_encoded_results_keep_their_original_format_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("source.png");
    image::RgbaImage::from_pixel(80, 40, image::Rgba([80, 160, 220, 128]))
        .save(&path)
        .unwrap();
    let source = imgconv_codecs::decode(&path).unwrap();
    let cancel = AtomicBool::new(false);
    for (format, mime) in [(Format::Jpeg, "image/jpeg"), (Format::Webp, "image/webp")] {
        let spec = Spec {
            format,
            ..Spec::default()
        };
        let expected =
            imgconv_codecs::encode(&source, &spec, &Engines::default(), &cancel).unwrap();
        assert!(expected.len() < 100 * 1024);
        for exact in [false, true] {
            let result = preview(&path, &spec, &Engines::default(), exact, &cancel).unwrap();
            assert_eq!(result.converted, expected);
            assert_eq!(result.converted_mime, mime);
            assert_eq!(result.output_bytes, exact.then_some(expected.len() as u64));
        }
    }
}
