//! Core unit tests: language detection, byte-size parsing, binary skipping, deep outlines,
//! and layered global + project TOML config merging.

mod common;

use common::build_sample_project;
use nyscope::config::{load_layered_config, parse_byte_size};
use nyscope::lang::detect_language;
use nyscope::metrics::{inspect_file_deep, measure_file};
use std::path::Path;

#[test]
fn unit_language_detection_and_byte_size_parsing() {
    assert_eq!(detect_language(Path::new("src/main.rs")).id, "rust");
    assert_eq!(detect_language(Path::new("web/app.tsx")).id, "tsx");
    assert_eq!(detect_language(Path::new("Dockerfile")).id, "dockerfile");
    assert_eq!(detect_language(Path::new("Makefile")).id, "makefile");
    assert_eq!(detect_language(Path::new("README.md")).id, "markdown");
    assert_eq!(detect_language(Path::new("unknown.xyz123")).id, "other");

    assert_eq!(parse_byte_size("25KB").expect("25KB"), 25 * 1024);
    assert_eq!(parse_byte_size("60KiB").expect("60KiB"), 60 * 1024);
    assert_eq!(parse_byte_size("1.5MB").expect("1.5MB"), 1_572_864);
    assert_eq!(parse_byte_size("4096").expect("4096"), 4096);
    assert!(parse_byte_size("not-a-size").is_err());
}

#[test]
fn unit_metrics_binary_skip_and_deep_outline() {
    let ws = build_sample_project("metrics");
    let bin = ws.root.join("assets/blob.bin");
    let skipped = measure_file(&bin, detect_language(&bin), true).expect("measure binary");
    assert!(
        skipped.is_none(),
        "binary file with NUL byte must be skipped"
    );

    let rs_path = ws.write_file(
        "src/outlined.rs",
        "// header comment\n\npub struct Demo {\n    pub x: usize,\n}\n\npub fn compute() {\n        let deeply_indented = \"this line is intentionally way longer than one hundred and twenty characters so NyScope deep inspector counts it reliably in tests!\";\n}\n",
    );
    let deep = inspect_file_deep(&rs_path).expect("deep inspect");
    assert_eq!(deep.metrics.comment_lines, 1);
    assert_eq!(deep.metrics.blank_lines, 2);
    assert_eq!(deep.long_lines_over_120, 1);
    assert_eq!(deep.max_indent_spaces, 8);
    assert!(
        deep.sections
            .iter()
            .any(|s| s.label.contains("pub struct Demo"))
    );
    assert!(
        deep.sections
            .iter()
            .any(|s| s.label.contains("pub fn compute"))
    );
}

#[test]
fn layered_global_and_project_config_merging() {
    let ws = build_sample_project("layered-cfg");
    ws.write_global_config(
        r#"
[appearance]
theme = "light"

[thresholds]
warn_lines = 200
max_lines = 500
warn_bytes = "20KB"
max_bytes = "50KB"
"#,
    );
    ws.write_file(
        ".nyscope.toml",
        r#"
[thresholds]
max_lines = 800

[[overrides]]
glob = "**/tests/**"
warn_lines = 600
max_lines = 1200
"#,
    );

    let loaded =
        load_layered_config(Some(&ws.root), None, Some(&ws.global_cfg)).expect("load layered");
    assert_eq!(loaded.sources.len(), 2);
    assert_eq!(loaded.value.appearance.theme, "light");
    assert_eq!(loaded.value.thresholds.warn_lines, 200);
    assert_eq!(loaded.value.thresholds.max_lines, 800);
    assert_eq!(loaded.value.thresholds.warn_bytes, 20 * 1024);
    assert_eq!(loaded.value.overrides.len(), 1);
    assert_eq!(loaded.value.overrides[0].glob, "**/tests/**");
}
