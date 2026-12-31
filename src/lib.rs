//! **NyScope** — Lightweight, configurable source code analyzer with dual-interface
//! Nyverune TUI + headless CLI/AI output powered by [`nyrui`].
//!
//! File size is a signal, not a verdict. NyScope helps developers and AI coding agents spot
//! oversized source files early, explore directory hotspots, inspect structural outlines, and
//! enforce clean CI gates with layered global (`~/.config/nyscope/config.toml`) and per-project
//! (`.nyscope.toml`) configuration.

pub mod actions;
pub mod config;
pub mod lang;
pub mod metrics;
pub mod report;
pub mod scanner;
pub mod tui;

use crate::actions::{
    CheckGateStatus, CheckProject, DirectoryTree, InitProjectConfig, InspectFile, LanguageStats,
    ManageConfig, ScanProject, TopFiles,
};
use crate::config::{
    ConfigStore, NyScopeConfig, apply_configured_flags, extract_wrapper_args, load_layered_config,
};
use crate::scanner::AnalyzerService;
use crate::tui::clipboard::default_clipboard;
use nyrui::prelude::*;
use std::ffi::OsString;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Known top-level CLI subcommands and aliases registered on NyScope.
const KNOWN_SUBCOMMANDS: &[&str] = &[
    "scan", "s", "ls", "check", "ci", "lint", "top", "tree", "dirs", "hotspots", "stats",
    "summary", "inspect", "show", "init", "config", "help",
];

/// Builds the dual-interface NyScope [`Application`] alongside its shared [`CheckGateStatus`].
#[must_use]
pub fn build_application_with_services(
    root_dir: PathBuf,
    loaded_config: LoadedConfig<NyScopeConfig>,
    config_store: ConfigStore,
    clipboard: Clipboard,
) -> (Application, CheckGateStatus) {
    let check_gate = CheckGateStatus::new();
    let ctx = AppContext::new()
        .with_service(AnalyzerService::new())
        .with_service(config_store)
        .with_service(check_gate.clone())
        .with_service(clipboard);

    let app = Application::new("nyscope", ctx)
        .version(env!("CARGO_PKG_VERSION"))
        .about(
            "Lightweight, configurable source code analyzer with Nyverune TUI, CI gates, and AI-ready digests.",
        )
        .configure_command(|cmd| {
            cmd.arg(
                clap::Arg::new("profile")
                    .short('P')
                    .long("profile")
                    .value_name("NAME")
                    .global(true)
                    .help("Apply named `[profiles.<name>]` CLI flag preset from config"),
            )
            .arg(
                clap::Arg::new("no_default_flags")
                    .long("no-default-flags")
                    .action(clap::ArgAction::SetTrue)
                    .global(true)
                    .help("Disable automatic `[cli]` flags from `.nyscope.toml` / `config.toml`"),
            )
        })
        .register_cli_action::<ScanProject>()
        .register_cli_action::<CheckProject>()
        .register_cli_action::<TopFiles>()
        .register_cli_action::<DirectoryTree>()
        .register_cli_action::<LanguageStats>()
        .register_cli_action::<InspectFile>()
        .register_cli_action::<InitProjectConfig>()
        .register_cli_action::<ManageConfig>()
        .tui_runner(move |launch| tui::run_interactive_tui(root_dir, loaded_config, launch));

    (app, check_gate)
}

/// Executes NyScope with explicit arguments, TTY status, config directory overrides, and IO sinks.
///
/// Behavior:
/// - Bare `nyscope` on an interactive TTY launches the Nyverune TUI.
/// - Bare `nyscope` when piped (`is_terminal == false`) automatically runs headless `scan`.
/// - `nyscope check` writes full structured output to `stdout` and returns exit code `1` when
///   threshold gates fail.
#[allow(clippy::too_many_arguments)]
pub async fn run_nyscope_with_io<I, T>(
    args: I,
    root_dir: PathBuf,
    global_config_dir: Option<&Path>,
    clipboard: Clipboard,
    is_terminal: bool,
    stdout: &mut dyn io::Write,
    stderr: &mut dyn io::Write,
) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let raw_args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let extracted = match extract_wrapper_args(raw_args) {
        Ok(e) => e,
        Err(err) => {
            let _ = writeln!(stderr, "error: {err}");
            return err.to_exit_code();
        }
    };
    let piped_args = maybe_inject_piped_scan(extracted.cleaned_args, is_terminal);

    let config_dir = extracted
        .target_hint
        .as_deref()
        .map(|p| {
            let resolved = if p.is_absolute() {
                p.to_path_buf()
            } else {
                root_dir.join(p)
            };
            if resolved.is_file() {
                resolved.parent().unwrap_or(&resolved).to_path_buf()
            } else {
                resolved
            }
        })
        .filter(|p| p.exists())
        .unwrap_or_else(|| root_dir.clone());

    let loaded = load_layered_config(
        Some(&config_dir),
        extracted.explicit_config.as_deref(),
        global_config_dir,
    )
    .unwrap_or_else(|_| LoadedConfig {
        value: NyScopeConfig::default(),
        sources: Vec::new(),
        global_path: None,
        project_path: None,
        explicit_path: None,
    });

    let effective_args = match apply_configured_flags(
        piped_args,
        &loaded.value,
        extracted.profile.as_deref(),
        extracted.no_default_flags,
    ) {
        Ok(a) => a,
        Err(err) => {
            let _ = writeln!(stderr, "error: {err}");
            return err.to_exit_code();
        }
    };

    let config_store = match global_config_dir {
        Some(gdir) => ConfigStore::with_global_dir(loaded.clone(), gdir),
        None => ConfigStore::new(loaded.clone()),
    };

    let (app, check_gate) =
        build_application_with_services(root_dir, loaded, config_store, clipboard);

    let code = app
        .run_with_args_and_io(effective_args, is_terminal, stdout, stderr)
        .await;

    if code == ExitCode::SUCCESS && check_gate.is_failed() {
        ExitCode::from(1)
    } else {
        code
    }
}

/// Executes NyScope using real process `std::env::args_os()`, current working directory, and stdio.
pub async fn run_cli() -> ExitCode {
    let root_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let is_terminal = io::stdout().is_terminal();
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    run_nyscope_with_io(
        std::env::args_os(),
        root_dir,
        None,
        default_clipboard(),
        is_terminal,
        &mut stdout,
        &mut stderr,
    )
    .await
}

/// When `stdout` is not a TTY (e.g. piped to `jq`, `awk`, or an AI agent) and no subcommand or
/// `--help`/`--version` flag was given, inject `scan` so bare `nyscope | ...` degrades cleanly
/// instead of attempting to open an interactive TUI.
fn maybe_inject_piped_scan(args: Vec<OsString>, is_terminal: bool) -> Vec<OsString> {
    if is_terminal || args.is_empty() {
        return args;
    }
    let rest = &args[1..];
    let has_meta_or_subcmd = rest.iter().any(|arg| {
        let s = arg.to_string_lossy();
        matches!(s.as_ref(), "-h" | "--help" | "-V" | "--version")
            || KNOWN_SUBCOMMANDS.contains(&s.as_ref())
    });
    if has_meta_or_subcmd {
        return args;
    }
    let mut rewritten = Vec::with_capacity(args.len() + 1);
    rewritten.push(args[0].clone());
    rewritten.push(OsString::from("scan"));
    rewritten.extend_from_slice(rest);
    rewritten
}
