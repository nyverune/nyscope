//! End-to-end tests for `[cli]` automatic flags, named `[profiles.<name>]` presets,
//! `--profile` / `-P`, `--no-default-flags`, layered merging, and validation.

mod common;

use common::{build_sample_project, run_cli};
use std::process::ExitCode;

#[tokio::test]
async fn cli_defaults_apply_automatically_and_cli_args_override_toml() {
    let ws = build_sample_project("cli-defaults");
    ws.write_file(
        ".nyscope.toml",
        r#"
[thresholds]
warn_lines = 300
max_lines = 1000

[cli]
global = ["--format", "json"]
check = ["--strict"]
scan = ["--only-exceeded"]
"#,
    );

    let root_str = ws.root.to_string_lossy().to_string();

    // 1. `nyscope check` automatically gets `--strict` + `--format json` from `[cli]` -> fails on warnings!
    let (code, stdout, stderr) = run_cli(&ws, &["nyscope", "check", &root_str], false).await;
    assert_eq!(
        code,
        ExitCode::from(1),
        "stderr: {stderr}, stdout: {stdout}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&stdout).expect("auto-injected --format json must produce JSON");
    assert_eq!(json["strict"], true);
    assert_eq!(json["passed"], false);

    // 2. Explicit CLI `--format plain` overrides TOML `--format json` cleanly (no duplicate arg error!)
    let (plain_code, plain_out, plain_err) = run_cli(
        &ws,
        &["nyscope", "scan", &root_str, "--format", "plain"],
        false,
    )
    .await;
    assert_eq!(plain_code, ExitCode::SUCCESS, "stderr: {plain_err}");
    assert!(plain_out.contains("src/giant.rs"));
    assert!(
        !plain_out.contains("src/small.rs"),
        "TOML --only-exceeded still applied"
    );
    assert!(
        !plain_out.trim_start().starts_with('{'),
        "explicit --format plain must override json"
    );

    // 3. `--no-default-flags` disables `[cli]` so `check` passes without `--strict`
    let (bypass_code, bypass_out, bypass_err) = run_cli(
        &ws,
        &["nyscope", "--no-default-flags", "check", &root_str],
        false,
    )
    .await;
    assert_eq!(
        bypass_code,
        ExitCode::SUCCESS,
        "stderr: {bypass_err}, stdout: {bypass_out}"
    );
    assert!(bypass_out.starts_with("PASS\t"));
}

#[tokio::test]
async fn named_profiles_layer_over_cli_defaults_and_validate_missing() {
    let ws = build_sample_project("cli-profiles");
    ws.write_global_config(
        r#"
[profiles.ai]
global = ["--ai"]
scan = ["--only-exceeded", "--limit", "1"]
"#,
    );
    ws.write_file(
        ".nyscope.toml",
        r#"
[thresholds]
warn_lines = 300
max_lines = 1000

[cli]
global = ["--format", "json"]

[profiles.ci]
check = ["--strict", "--ai"]
"#,
    );

    let root_str = ws.root.to_string_lossy().to_string();

    // 1. Global profile `-P ai` works alongside project `.nyscope.toml`
    let (ai_code, ai_out, ai_err) = run_cli(
        &ws,
        &[
            "nyscope", "-P", "ai", "scan", &root_str, "--format", "plain",
        ],
        false,
    )
    .await;
    assert_eq!(ai_code, ExitCode::SUCCESS, "stderr: {ai_err}");
    assert!(ai_out.starts_with("NYSCOPE_SCAN "));
    let file_lines: Vec<&str> = ai_out.lines().skip(1).collect();
    assert_eq!(
        file_lines.len(),
        1,
        "profile --limit 1 must cap output: {ai_out}"
    );

    // 2. Project profile `--profile ci` works after the subcommand too (`nyscope check --profile ci`)
    let (ci_code, ci_out, ci_err) = run_cli(
        &ws,
        &[
            "nyscope",
            "check",
            &root_str,
            "--profile",
            "ci",
            "--format",
            "plain",
        ],
        false,
    )
    .await;
    assert_eq!(ci_code, ExitCode::from(1), "stderr: {ci_err}");
    assert!(ci_out.contains("NYSCOPE_CHECK status=FAIL strict=true"));

    // 3. Unknown profile returns clear error listing available profiles
    let (missing_code, _, missing_err) = run_cli(
        &ws,
        &["nyscope", "--profile", "nope", "scan", &root_str],
        false,
    )
    .await;
    assert_ne!(missing_code, ExitCode::SUCCESS);
    assert!(missing_err.contains("profile `nope` not found"));
    assert!(missing_err.contains("ai") && missing_err.contains("ci"));

    // 4. `nyscope --help` stays untouched even with `[cli]` configured
    let (help_code, help_out, _) = run_cli(&ws, &["nyscope", "--help"], false).await;
    assert_eq!(help_code, ExitCode::SUCCESS);
    assert!(help_out.contains("--profile"));
    assert!(help_out.contains("--no-default-flags"));
}

#[tokio::test]
async fn config_validate_rejects_invalid_cli_flags() {
    let ws = build_sample_project("cli-validate");
    ws.write_file(
        ".nyscope.toml",
        r#"
[cli]
check = ["--help"]
"#,
    );
    let root_str = ws.root.to_string_lossy().to_string();
    let (code, _, stderr) =
        run_cli(&ws, &["nyscope", "config", &root_str, "--validate"], false).await;
    assert_ne!(code, ExitCode::SUCCESS);
    assert!(
        stderr.contains("cannot inject meta flag"),
        "expected validation error, got: {stderr}"
    );
}
