//! Integration tests covering v0.2.0 features:
//! - `threshold_metric = "code"` (TOML, per-override, and CLI `--metric code`)
//! - Proportional `warn_bytes` / `max_bytes` scaling in `[[overrides]]`
//! - Language-filtered `[[overrides]]` (`languages = [...]`) & Vue/Terraform/Dockerfile detection
//! - Git `--staged` / `--changed` net line deltas (`delta_lines`)

mod common;

use common::{TempWorkspace, run_cli};
use nyscope::lang::{detect_language, language_matches_filter};
use serde_json::Value;
use std::path::Path;
use std::process::{Command, ExitCode};

#[test]
fn language_detection_covers_vue_terraform_shell_and_dockerfiles() {
    let vue = detect_language(Path::new("src/components/TaskCard.vue"));
    assert_eq!(vue.id, "vue");
    assert!(language_matches_filter(vue, "vue"));
    assert!(language_matches_filter(vue, "component"));

    let tf = detect_language(Path::new("infra/main.tf"));
    assert_eq!(tf.id, "terraform");
    assert!(language_matches_filter(tf, "terraform"));
    assert!(language_matches_filter(tf, "hcl"));

    let docker = detect_language(Path::new("deploy/Dockerfile.prod"));
    assert_eq!(docker.id, "dockerfile");
    assert!(language_matches_filter(docker, "docker"));

    let sh = detect_language(Path::new("scripts/deploy.sh"));
    assert_eq!(sh.id, "shell");
    assert!(language_matches_filter(sh, "bash"));
}

#[tokio::test]
async fn threshold_metric_code_avoids_penalizing_comments_and_blank_lines() {
    let ws = TempWorkspace::new("metric-code");
    let mut py = String::new();
    for i in 0..35 {
        py.push_str(&format!("# documentation line {i}\n"));
    }
    for _ in 0..10 {
        py.push('\n');
    }
    for i in 0..8 {
        py.push_str(&format!("def fn_{i}(): return {i}\n"));
    }
    ws.write_file("src/topology.py", &py);
    ws.write_file(
        ".nyscope.toml",
        r#"
[thresholds]
warn_lines = 20
max_lines = 40
warn_bytes = "25KB"
max_bytes = "60KB"
"#,
    );

    let root_str = ws.root.to_string_lossy().to_string();

    // Default `lines` metric flags topology.py (53 total lines >= 40 max)
    let (code_lines, stdout_lines, _) = run_cli(
        &ws,
        &["nyscope", "check", &root_str, "--format", "json"],
        false,
    )
    .await;
    assert_eq!(code_lines, ExitCode::FAILURE);
    let json_lines: Value = serde_json::from_str(&stdout_lines).expect("json");
    assert_eq!(json_lines["passed"], false);

    // `--metric code` evaluates only the 8 code lines -> clean pass!
    let (code_code, stdout_code, stderr_code) = run_cli(
        &ws,
        &[
            "nyscope", "check", &root_str, "--metric", "code", "--strict", "--format", "json",
        ],
        false,
    )
    .await;
    assert_eq!(code_code, ExitCode::SUCCESS, "stderr={stderr_code}");
    let json_code: Value = serde_json::from_str(&stdout_code).expect("json");
    assert_eq!(json_code["passed"], true);
    assert_eq!(json_code["thresholds"]["threshold_metric"], "code");
}

#[tokio::test]
async fn overrides_scale_bytes_proportionally_and_support_language_filters() {
    let ws = TempWorkspace::new("override-lang-bytes");
    // ~32 KB Markdown file with 400 lines (exceeds base 25KB, fits proportionally scaled 50KB)
    let mut md = String::new();
    for i in 0..400 {
        md.push_str(&format!(
            "| row-{i:03} | architecture documentation column | mermaid node value |\n"
        ));
    }
    let md_path = ws.write_file("README.md", &md);
    ws.write_file("infra/network.tf", &"# terraform comment\n".repeat(40));
    ws.write_file(
        ".nyscope.toml",
        r#"
[thresholds]
warn_lines = 300
max_lines = 600
warn_bytes = "25KB"
max_bytes = "60KB"

[[overrides]]
languages = ["markdown"]
warn_lines = 600
max_lines = 1200

[[overrides]]
languages = ["terraform"]
threshold_metric = "code"
warn_lines = 10
max_lines = 20
"#,
    );

    let root_str = ws.root.to_string_lossy().to_string();
    let (code, stdout, stderr) = run_cli(
        &ws,
        &[
            "nyscope", "check", &root_str, "--strict", "--format", "json",
        ],
        false,
    )
    .await;
    assert_eq!(code, ExitCode::SUCCESS, "stdout={stdout}\nstderr={stderr}");

    let md_str = md_path.to_string_lossy().to_string();
    let (ic, istdout, _) = run_cli(
        &ws,
        &["nyscope", "inspect", &md_str, "--format", "json"],
        false,
    )
    .await;
    assert_eq!(ic, ExitCode::SUCCESS);
    let json_md: Value = serde_json::from_str(&istdout).expect("md inspect");
    assert_eq!(json_md["finding"]["matched_override"], "lang:markdown");
    // 25 KiB scaled by 600 / 300 = 50 KiB (51200 bytes)
    assert_eq!(
        json_md["finding"]["effective_thresholds"]["warn_bytes"],
        50 * 1024
    );
    assert_eq!(
        json_md["finding"]["effective_thresholds"]["max_bytes"],
        120 * 1024
    );
}

#[tokio::test]
async fn git_staged_reports_net_line_deltas_in_json_table_and_ai() {
    let ws = TempWorkspace::new("staged-delta");
    let git = |args: &[&str]| {
        let status = Command::new("git")
            .arg("-C")
            .arg(&ws.root)
            .args(args)
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    };

    git(&["init", "-q"]);
    git(&["config", "user.email", "test@nyverune.dev"]);
    git(&["config", "user.name", "NyScope Test"]);
    ws.write_file("src/app.ts", "export const a = 1;\nexport const b = 2;\n");
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "init"]);

    // Stage +10 added lines
    let mut updated = String::from("export const a = 1;\nexport const b = 2;\n");
    for i in 0..10 {
        updated.push_str(&format!("export const extra_{i} = {i};\n"));
    }
    ws.write_file("src/app.ts", &updated);
    git(&["add", "src/app.ts"]);

    let root_str = ws.root.to_string_lossy().to_string();

    let (code, stdout, stderr) = run_cli(
        &ws,
        &["nyscope", "scan", &root_str, "--staged", "--format", "json"],
        false,
    )
    .await;
    assert_eq!(code, ExitCode::SUCCESS, "stderr={stderr}");
    let json: Value = serde_json::from_str(&stdout).expect("scan staged json");
    assert_eq!(json["files"][0]["path"], "src/app.ts");
    assert_eq!(json["files"][0]["delta_lines"], 10);

    let (_, ai_text, _) = run_cli(
        &ws,
        &["nyscope", "scan", &root_str, "--staged", "--ai"],
        false,
    )
    .await;
    assert!(
        ai_text.contains("diff=+10L"),
        "expected diff=+10L in AI digest, got: {ai_text}"
    );

    let (_, table_text, _) = run_cli(
        &ws,
        &[
            "nyscope", "scan", &root_str, "--staged", "--format", "table",
        ],
        true,
    )
    .await;
    assert!(
        table_text.contains("DELTA") && table_text.contains("+10L"),
        "expected DELTA column with +10L in table, got: {table_text}"
    );
}

#[tokio::test]
async fn cli_reports_display_active_threshold_metric_and_clean_pass_output() {
    let ws = TempWorkspace::new("metric-visibility");
    let py = format!(
        "{}{}",
        "# comment\n".repeat(35),
        "def f(): return 1\n".repeat(8)
    );
    ws.write_file("src/service.py", &py);
    let root = ws.root.to_string_lossy().to_string();

    let cfg = |f: &'static str| ["nyscope", "config", &root, "--validate", "--format", f];
    let chk = |f: &'static str| ["nyscope", "check", &root, "--strict", "--format", f];

    for (metric, expect_pass) in [("lines", false), ("code", true)] {
        let toml = format!(
            "[thresholds]\nthreshold_metric = \"{metric}\"\nwarn_lines = 20\nmax_lines = 40\nwarn_bytes = \"25KB\"\nmax_bytes = \"60KB\"\n"
        );
        ws.write_file(".nyscope.toml", &toml);

        let (c, tbl, err) = run_cli(&ws, &cfg("table"), true).await;
        assert_eq!(c, ExitCode::SUCCESS, "stderr={err}");
        assert!(tbl.contains(&format!(
            "metric = {metric} · warn_lines = 20 · max_lines = 40"
        )));

        let (c, pln, _) = run_cli(&ws, &cfg("plain"), false).await;
        assert_eq!(c, ExitCode::SUCCESS);
        assert!(pln.contains(&format!("threshold_metric\t{metric}\n")));

        let (c, js, _) = run_cli(&ws, &cfg("json"), false).await;
        assert_eq!(c, ExitCode::SUCCESS);
        let cfg_json: Value = serde_json::from_str(&js).expect("config json");
        assert_eq!(cfg_json["schema_version"], 1);
        assert_eq!(cfg_json["config"]["thresholds"]["threshold_metric"], metric);

        let (c, scan_tbl, _) =
            run_cli(&ws, &["nyscope", "scan", &root, "--format", "table"], true).await;
        assert_eq!(c, ExitCode::SUCCESS);
        assert!(scan_tbl.contains(&format!("limits: 20/40L ({metric}), 25KB/60KB")));

        let (c, chk_tbl, _) = run_cli(&ws, &chk("table"), true).await;
        assert_eq!(c == ExitCode::SUCCESS, expect_pass);
        assert!(chk_tbl.contains(&format!("limits: 20/40L ({metric}), 25KB/60KB")));
        if expect_pass {
            assert!(chk_tbl.contains("All 1 scanned files are within thresholds."));
            assert!(!chk_tbl.contains("No matching files found."));
        }

        let (_, chk_js, _) = run_cli(&ws, &chk("json"), false).await;
        let chk_json: Value = serde_json::from_str(&chk_js).expect("check json");
        assert_eq!(chk_json["schema_version"], 1);
        assert_eq!(chk_json["passed"], expect_pass);
        assert_eq!(chk_json["thresholds"]["threshold_metric"], metric);

        let (_, chk_ai, _) =
            run_cli(&ws, &["nyscope", "check", &root, "--strict", "--ai"], false).await;
        assert!(chk_ai.starts_with("NYSCOPE_CHECK "));
        assert_eq!(chk_ai.contains("metric=code"), metric == "code");
    }
}
