//! Headless CLI subcommands, CI exit codes, AI digests, piped fallback, and Git `--changed` tests.

mod common;

use common::{build_sample_project, generate_rust_file, run_cli};
use std::fs;
use std::process::{Command, ExitCode};

#[tokio::test]
async fn cli_scan_json_ai_and_overrides_work() {
    let ws = build_sample_project("cli-scan");
    ws.write_file(
        ".nyscope.toml",
        "[[overrides]]\nglob = \"**/tests/**\"\nwarn_lines = 600\nmax_lines = 1200\n",
    );

    let root_str = ws.root.to_string_lossy().to_string();
    let (code, stdout, stderr) = run_cli(
        &ws,
        &["nyscope", "scan", &root_str, "--format", "json"],
        false,
    )
    .await;
    assert_eq!(code, ExitCode::SUCCESS, "stderr: {stderr}");
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(json["schema_version"], 1);
    assert_eq!(json["summary"]["files_crit"], 1);
    assert_eq!(json["summary"]["files_warn"], 1);

    let files = json["files"].as_array().expect("files array");
    let test_file = files
        .iter()
        .find(|f| f["path"] == "tests/big_suite.rs")
        .expect("tests/big_suite.rs present");
    assert_eq!(test_file["severity"], "ok");
    assert_eq!(test_file["matched_override"], "**/tests/**");

    let (ai_code, ai_out, ai_err) = run_cli(
        &ws,
        &["nyscope", "scan", &root_str, "--only-exceeded", "--ai"],
        false,
    )
    .await;
    assert_eq!(ai_code, ExitCode::SUCCESS, "stderr: {ai_err}");
    assert!(ai_out.starts_with("NYSCOPE_SCAN "));
    assert!(ai_out.contains("CRIT ") && ai_out.contains("src/giant.rs"));
    assert!(ai_out.contains("WARN ") && ai_out.contains("src/medium.rs"));
    assert!(!ai_out.contains("src/small.rs"));
}

#[tokio::test]
async fn cli_check_exit_codes_and_stdout_json_integrity() {
    let ws = build_sample_project("cli-check");
    let root_str = ws.root.to_string_lossy().to_string();

    let (code, stdout, stderr) = run_cli(
        &ws,
        &["nyscope", "check", &root_str, "--format", "json"],
        false,
    )
    .await;
    assert_eq!(code, ExitCode::from(1), "stderr: {stderr}");
    let json: serde_json::Value =
        serde_json::from_str(&stdout).expect("check failure must still emit valid JSON");
    assert_eq!(json["passed"], false);
    assert_eq!(json["summary"]["files_crit"], 1);

    let (pass_code, pass_out, _) = run_cli(
        &ws,
        &[
            "nyscope",
            "check",
            &root_str,
            "--max-lines",
            "1000",
            "--format",
            "json",
        ],
        false,
    )
    .await;
    assert_eq!(pass_code, ExitCode::SUCCESS);
    let pass_json: serde_json::Value = serde_json::from_str(&pass_out).expect("valid JSON");
    assert_eq!(pass_json["passed"], true);

    let (strict_code, strict_out, _) = run_cli(
        &ws,
        &[
            "nyscope",
            "check",
            &root_str,
            "--max-lines",
            "1000",
            "--strict",
            "--ai",
        ],
        false,
    )
    .await;
    assert_eq!(strict_code, ExitCode::from(1));
    assert!(strict_out.contains("NYSCOPE_CHECK status=FAIL strict=true"));
}

#[tokio::test]
async fn cli_top_tree_stats_inspect_init_config_and_piped_fallback() {
    let ws = build_sample_project("cli-subcmds");
    let root_str = ws.root.to_string_lossy().to_string();

    let (init_code, init_out, init_err) =
        run_cli(&ws, &["nyscope", "init", &root_str], false).await;
    assert_eq!(init_code, ExitCode::SUCCESS, "stderr: {init_err}");
    assert!(init_out.contains(".nyscope.toml"));
    assert!(
        fs::read_to_string(ws.root.join(".nyscope.toml"))
            .expect("toml")
            .contains("target/**")
    );

    let (dup_code, _, _) = run_cli(&ws, &["nyscope", "init", &root_str], false).await;
    assert_ne!(dup_code, ExitCode::SUCCESS);

    let (force_code, _, _) = run_cli(&ws, &["nyscope", "init", &root_str, "--force"], false).await;
    assert_eq!(force_code, ExitCode::SUCCESS);

    let (glob_code, _, glob_err) = run_cli(&ws, &["nyscope", "init", "--global"], false).await;
    assert_eq!(glob_code, ExitCode::SUCCESS, "stderr: {glob_err}");
    assert!(ws.global_cfg.join("config.toml").is_file());

    let (cfg_code, cfg_out, _) = run_cli(
        &ws,
        &[
            "nyscope",
            "config",
            &root_str,
            "--validate",
            "--format",
            "json",
        ],
        false,
    )
    .await;
    assert_eq!(cfg_code, ExitCode::SUCCESS);
    let cfg_json: serde_json::Value = serde_json::from_str(&cfg_out).expect("config json");
    assert_eq!(cfg_json["valid"], true);
    assert_eq!(cfg_json["layers"].as_array().expect("layers").len(), 2);

    let (top_code, top_out, _) = run_cli(
        &ws,
        &[
            "nyscope", "top", "2", "--path", &root_str, "--format", "json",
        ],
        false,
    )
    .await;
    assert_eq!(top_code, ExitCode::SUCCESS);
    let top_json: serde_json::Value = serde_json::from_str(&top_out).expect("top json");
    assert_eq!(top_json["files"].as_array().expect("files").len(), 2);
    assert_eq!(top_json["files"][0]["path"], "src/giant.rs");

    let (tree_code, tree_out, _) = run_cli(
        &ws,
        &[
            "nyscope", "tree", &root_str, "--depth", "2", "--over", "--format", "json",
        ],
        false,
    )
    .await;
    assert_eq!(tree_code, ExitCode::SUCCESS);
    let tree_json: serde_json::Value = serde_json::from_str(&tree_out).expect("tree json");
    assert!(
        tree_json["directories"]
            .as_array()
            .expect("dirs")
            .iter()
            .any(|d| d["path"] == "src")
    );

    let (stats_code, stats_out, _) = run_cli(
        &ws,
        &["nyscope", "stats", &root_str, "--format", "json"],
        false,
    )
    .await;
    assert_eq!(stats_code, ExitCode::SUCCESS);
    let stats_json: serde_json::Value = serde_json::from_str(&stats_out).expect("stats json");
    let langs = stats_json["languages"].as_array().expect("langs");
    assert!(langs.iter().any(|l| l["language_id"] == "rust"));
    assert!(langs.iter().any(|l| l["language_id"] == "typescript"));

    let giant_path = ws.root.join("src/giant.rs").to_string_lossy().to_string();
    let (insp_code, insp_out, insp_err) =
        run_cli(&ws, &["nyscope", "inspect", &giant_path, "--ai"], false).await;
    assert_eq!(insp_code, ExitCode::SUCCESS, "stderr: {insp_err}");
    assert!(insp_out.starts_with("NYSCOPE_INSPECT CRIT "));
    assert!(insp_out.contains("pub fn entry_point()"));

    let (pipe_code, pipe_out, pipe_err) = run_cli(&ws, &["nyscope", &root_str], false).await;
    assert_eq!(pipe_code, ExitCode::SUCCESS, "stderr: {pipe_err}");
    assert!(pipe_out.contains("src/giant.rs") && !pipe_out.contains("\x1b["));
}

#[tokio::test]
async fn cli_git_changed_scoping_only_scans_modified_files() {
    let ws = build_sample_project("git-changed");
    let Ok(st) = Command::new("git")
        .arg("-C")
        .arg(&ws.root)
        .args(["init", "-q"])
        .status()
    else {
        return;
    };
    assert!(st.success());

    for args in [
        &["config", "user.email", "test@nyverune.dev"][..],
        &["config", "user.name", "NyScope Test"][..],
        &["add", "."][..],
        &["commit", "-q", "-m", "init"][..],
    ] {
        let status = Command::new("git")
            .arg("-C")
            .arg(&ws.root)
            .args(args)
            .status()
            .expect("git setup command");
        assert!(status.success(), "git {args:?} failed");
    }

    ws.write_file("src/small.rs", &generate_rust_file(45, 5, 5));

    let root_str = ws.root.to_string_lossy().to_string();
    let (code, stdout, stderr) = run_cli(
        &ws,
        &[
            "nyscope",
            "check",
            &root_str,
            "--changed",
            "--format",
            "json",
        ],
        false,
    )
    .await;
    assert_eq!(
        code,
        ExitCode::SUCCESS,
        "stderr: {stderr}, stdout: {stdout}"
    );
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("valid json");
    assert_eq!(json["passed"], true);
    assert_eq!(json["summary"]["files_scanned"], 1);

    // Stage only src/small.rs while modifying src/giant.rs unstaged -> `--staged` passes!
    ws.write_file("src/giant.rs", &generate_rust_file(640, 25, 15));
    let stage_small = Command::new("git")
        .arg("-C")
        .arg(&ws.root)
        .args(["add", "src/small.rs"])
        .status()
        .expect("git add small");
    assert!(stage_small.success());

    let (staged_ok, staged_out, _) = run_cli(
        &ws,
        &[
            "nyscope", "check", &root_str, "--staged", "--format", "json",
        ],
        false,
    )
    .await;
    assert_eq!(staged_ok, ExitCode::SUCCESS);
    let staged_json: serde_json::Value = serde_json::from_str(&staged_out).expect("staged json");
    assert_eq!(staged_json["summary"]["files_scanned"], 1);

    // Staging giant.rs causes `--staged` check to fail with exit code 1
    let stage_giant = Command::new("git")
        .arg("-C")
        .arg(&ws.root)
        .args(["add", "src/giant.rs"])
        .status()
        .expect("git add giant");
    assert!(stage_giant.success());
    let (staged_fail, _, _) =
        run_cli(&ws, &["nyscope", "check", &root_str, "--staged"], false).await;
    assert_eq!(staged_fail, ExitCode::from(1));
}
