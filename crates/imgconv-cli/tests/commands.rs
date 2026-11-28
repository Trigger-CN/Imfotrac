use std::process::Command;
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_imfotrac"))
}
#[test]
fn help_and_version_use_imfotrac_brand() {
    let help = cli().arg("--help").output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    assert!(text.contains("Trigger`s Image Form Transformer Client"));
    assert!(text.contains("Usage: imfotrac"));
    let version = cli().arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(
        String::from_utf8(version.stdout)
            .unwrap()
            .starts_with("imfotrac ")
    );
}
#[test]
fn capabilities_are_machine_readable() {
    let output = cli().args(["capabilities", "--json"]).output().unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["capabilities"].as_array().unwrap().len(), 4);
}
#[test]
fn dry_run_json_and_real_conversion() {
    let dir = tempfile::tempdir().unwrap();
    image::RgbImage::new(16, 16)
        .save(dir.path().join("test.png"))
        .unwrap();
    let output = cli()
        .arg("convert")
        .arg(dir.path())
        .args(["--to", "webp", "--dry-run", "--json"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!dir.path().join("converted").exists());
    let events: Vec<serde_json::Value> = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(events.last().unwrap()["type"], "summary");
    assert_eq!(events.last().unwrap()["data"]["executed"], false);
    let converted = cli()
        .arg("convert")
        .arg(dir.path())
        .args(["--to", "webp", "--json"])
        .output()
        .unwrap();
    assert!(
        converted.status.success(),
        "{}",
        String::from_utf8_lossy(&converted.stderr)
    );
    assert!(dir.path().join("converted/test.webp").exists());
    assert!(
        String::from_utf8(converted.stdout)
            .unwrap()
            .lines()
            .all(|l| serde_json::from_str::<serde_json::Value>(l).is_ok())
    );
}
#[test]
fn invalid_input_and_incompatible_options_exit_two() {
    let invalid = cli()
        .args(["convert", "missing-file.png", "--to", "jpeg", "--json"])
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(2));
    let wrong = cli()
        .args([
            "convert",
            "unused.png",
            "--to",
            "jpeg",
            "--png-mode",
            "lossy",
        ])
        .output()
        .unwrap();
    assert_eq!(wrong.status.code(), Some(2));
}
