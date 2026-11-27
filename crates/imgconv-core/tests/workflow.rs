use imgconv_core::*;
use std::sync::atomic::AtomicBool;

fn fixture(root: &std::path::Path, name: &str) -> std::path::PathBuf {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image::RgbaImage::from_fn(12, 8, |x, y| {
        image::Rgba([x as u8 * 15, y as u8 * 25, 130, if x < 4 { 0 } else { 255 }])
    })
    .save(&path)
    .unwrap();
    path
}
fn discover(path: &std::path::Path) -> Scan {
    scan(
        &[path.to_owned()],
        true,
        None,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap()
}
#[test]
fn recursive_scan_excludes_output_and_deduplicates() {
    let dir = tempfile::tempdir().unwrap();
    let a = fixture(dir.path(), "a.png");
    fixture(dir.path(), "sub/b.png");
    fixture(dir.path(), "converted/old.png");
    let s = scan(
        &[dir.path().to_owned(), a],
        true,
        None,
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap();
    assert_eq!(s.assets.len(), 2);
    assert_eq!(
        scan(
            &[dir.path().to_owned()],
            false,
            None,
            &AtomicBool::new(false),
            |_| {}
        )
        .unwrap()
        .assets
        .len(),
        1
    );
}
#[test]
fn conversion_all_formats_and_safe_rename() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), "a.png");
    let s = discover(dir.path());
    for format in [Format::Png, Format::Jpeg, Format::Webp] {
        let options = BatchOptions {
            spec: Spec {
                format,
                ..Spec::default()
            },
            ..BatchOptions::default()
        };
        let plan = create_plan(&s.assets, options.clone()).unwrap();
        let summary = run(&plan, &Engines::default(), &AtomicBool::new(false), |_| {}).unwrap();
        assert_eq!(summary.succeeded, 1);
        assert!(plan.jobs[0].output.exists());
        let next = create_plan(&s.assets, options).unwrap();
        assert_ne!(next.jobs[0].output, plan.jobs[0].output);
    }
    assert!(dir.path().join("a.png").exists());
}
#[test]
fn dry_plan_has_no_output_side_effects_and_rejects_source_root() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), "a.png");
    let s = discover(dir.path());
    create_plan(&s.assets, BatchOptions::default()).unwrap();
    assert!(!dir.path().join("converted").exists());
    assert!(
        create_plan(
            &s.assets,
            BatchOptions {
                output: Some(dir.path().to_owned()),
                ..BatchOptions::default()
            }
        )
        .is_err()
    );
}
#[test]
fn cancellation_and_source_change() {
    let dir = tempfile::tempdir().unwrap();
    let path = fixture(dir.path(), "a.png");
    let s = discover(dir.path());
    let plan = create_plan(&s.assets, BatchOptions::default()).unwrap();
    assert_eq!(
        run(&plan, &Engines::default(), &AtomicBool::new(true), |_| {})
            .unwrap()
            .cancelled,
        1
    );
    std::fs::write(path, b"changed").unwrap();
    assert_eq!(
        run(&plan, &Engines::default(), &AtomicBool::new(false), |_| {})
            .unwrap()
            .failed,
        1
    );
}
#[test]
fn webp_lossless_and_png_lossless_preserve_pixels() {
    let dir = tempfile::tempdir().unwrap();
    let path = fixture(dir.path(), "a.png");
    let original = image::open(&path).unwrap().to_rgba8();
    let s = discover(dir.path());
    for format in [Format::Png, Format::Webp] {
        let plan = create_plan(
            &s.assets,
            BatchOptions {
                spec: Spec {
                    format,
                    webp_lossless: true,
                    ..Spec::default()
                },
                ..BatchOptions::default()
            },
        )
        .unwrap();
        let summary = run(&plan, &Engines::default(), &AtomicBool::new(false), |_| {}).unwrap();
        assert_eq!(summary.succeeded, 1);
        assert_eq!(
            image::open(&plan.jobs[0].output).unwrap().to_rgba8(),
            original
        );
    }
}
#[test]
fn preview_reports_real_size_only_in_exact_mode() {
    let dir = tempfile::tempdir().unwrap();
    let path = fixture(dir.path(), "a.png");
    let quick = preview(
        &path,
        &Spec::default(),
        &Engines::default(),
        false,
        &AtomicBool::new(false),
    )
    .unwrap();
    let exact = preview(
        &path,
        &Spec::default(),
        &Engines::default(),
        true,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(quick.output_bytes.is_none());
    assert!(exact.output_bytes.unwrap() > 0);
}
#[test]
fn missing_pngquant_is_explicit() {
    let spec = Spec {
        format: Format::Png,
        png_mode: PngMode::Lossy,
        ..Spec::default()
    };
    assert!(Engines::default().validate(&spec).is_err());
}

#[test]
fn dotted_filenames_keep_stem_when_renamed() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), "image.v2.png");
    let s = discover(dir.path());
    let plan = create_plan(&s.assets, BatchOptions::default()).unwrap();
    run(&plan, &Engines::default(), &AtomicBool::new(false), |_| {}).unwrap();
    let next = create_plan(&s.assets, BatchOptions::default()).unwrap();
    assert_eq!(next.jobs[0].output.file_name().unwrap(), "image.v2-1.webp");
}

#[test]
fn existing_output_skip_and_overwrite_are_explicit() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), "a.png");
    let s = discover(dir.path());
    let first = create_plan(&s.assets, BatchOptions::default()).unwrap();
    assert_eq!(
        run(&first, &Engines::default(), &AtomicBool::new(false), |_| {})
            .unwrap()
            .succeeded,
        1
    );
    let skip = create_plan(
        &s.assets,
        BatchOptions {
            conflict: Conflict::Skip,
            ..BatchOptions::default()
        },
    )
    .unwrap();
    assert_eq!(
        run(&skip, &Engines::default(), &AtomicBool::new(false), |_| {})
            .unwrap()
            .skipped,
        1
    );
    let overwrite = create_plan(
        &s.assets,
        BatchOptions {
            conflict: Conflict::Overwrite,
            ..BatchOptions::default()
        },
    )
    .unwrap();
    assert_eq!(
        run(
            &overwrite,
            &Engines::default(),
            &AtomicBool::new(false),
            |_| {}
        )
        .unwrap()
        .succeeded,
        1
    );
}

#[test]
fn invalid_picture_does_not_stop_valid_jobs() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), "valid.png");
    std::fs::write(dir.path().join("broken.png"), b"not a picture").unwrap();
    let s = discover(dir.path());
    let plan = create_plan(&s.assets, BatchOptions::default()).unwrap();
    let result = run(&plan, &Engines::default(), &AtomicBool::new(false), |_| {}).unwrap();
    assert_eq!((result.succeeded, result.failed), (1, 1));
}
