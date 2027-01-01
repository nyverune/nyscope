//! Shared test fixtures and headless CLI harness for NyScope integration tests.

use nyrui::prelude::Clipboard;
use nyscope::run_nyscope_with_io;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct TempWorkspace {
    pub root: PathBuf,
    pub global_cfg: PathBuf,
}

impl TempWorkspace {
    pub fn new(tag: &str) -> Self {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let base =
            std::env::temp_dir().join(format!("nyscope-test-{tag}-{}-{id}", std::process::id()));
        let root = base.join("project");
        let global_cfg = base.join("global-config");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&root).expect("create temp project dir");
        fs::create_dir_all(&global_cfg).expect("create temp global config dir");
        Self { root, global_cfg }
    }

    pub fn write_file(&self, rel: &str, content: &str) -> PathBuf {
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(&path, content).expect("write fixture file");
        path
    }

    #[allow(dead_code)]
    pub fn write_bytes(&self, rel: &str, bytes: &[u8]) -> PathBuf {
        let path = self.root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(&path, bytes).expect("write fixture bytes");
        path
    }

    #[allow(dead_code)]
    pub fn write_global_config(&self, toml_content: &str) -> PathBuf {
        let path = self.global_cfg.join("config.toml");
        fs::write(&path, toml_content).expect("write global config");
        path
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        if let Some(parent) = self.root.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }
}

#[allow(dead_code)]
pub fn generate_rust_file(code_lines: usize, comment_lines: usize, blank_lines: usize) -> String {
    let mut out = String::new();
    for i in 0..comment_lines {
        out.push_str(&format!("// Comment line {i}\n"));
    }
    out.push_str("pub fn entry_point() {\n");
    for i in 0..code_lines.saturating_sub(2) {
        out.push_str(&format!("    let val_{i} = {i} + 1;\n"));
    }
    out.push_str("}\n");
    for _ in 0..blank_lines {
        out.push('\n');
    }
    out
}

#[allow(dead_code)]
pub fn build_sample_project(tag: &str) -> TempWorkspace {
    let ws = TempWorkspace::new(tag);
    ws.write_file(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    ws.write_file("src/small.rs", &generate_rust_file(40, 5, 5));
    ws.write_file("src/medium.rs", &generate_rust_file(310, 20, 10));
    ws.write_file("src/giant.rs", &generate_rust_file(620, 25, 15));
    ws.write_file(
        "src/ui/widget.ts",
        "export function renderWidget() {\n  const x = 1;\n  return x;\n}\n",
    );
    ws.write_file("tests/big_suite.rs", &generate_rust_file(440, 10, 10));
    ws.write_bytes(
        "assets/blob.bin",
        &[0x7f, b'E', b'L', b'F', 0x00, 0x01, 0x02],
    );
    ws
}

#[allow(dead_code)]
pub async fn run_cli(
    ws: &TempWorkspace,
    args: &[&str],
    is_terminal: bool,
) -> (ExitCode, String, String) {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let code = run_nyscope_with_io(
        args.iter().copied(),
        ws.root.clone(),
        Some(&ws.global_cfg),
        Clipboard::memory(),
        is_terminal,
        &mut stdout,
        &mut stderr,
    )
    .await;
    (
        code,
        String::from_utf8(stdout).expect("utf8 stdout"),
        String::from_utf8(stderr).expect("utf8 stderr"),
    )
}
