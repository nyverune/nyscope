//! Primary scanning & CI gate actions (`scan`, `check`, `top`).

use crate::actions::{
    CheckGateStatus, ScanOverrides, build_scan_request, load_effective_config, resolve_target_root,
    run_analyzer,
};
use crate::report::{CheckReport, ScanReport};
use nyrui::prelude::*;

/// Analyze source files by line count and byte size with configurable thresholds.
#[action(id = "project.scan", cli = "scan", aliases = ["s", "ls"])]
#[allow(clippy::too_many_arguments)]
pub async fn scan_project(
    ctx: &AppContext,
    /// Target directory or file to scan (defaults to current directory).
    #[arg(value_name = "PATH")]
    path: Option<String>,
    /// Explicit TOML config file layered on top of global & project configs.
    #[arg(long, value_name = "FILE")]
    config: Option<String>,
    /// Threshold line metric: `lines` (total, default) or `code` (non-blank, non-comment).
    #[arg(long)]
    metric: Option<String>,
    /// Soft line-count warning threshold (default 300).
    #[arg(long)]
    warn_lines: Option<usize>,
    /// Hard line-count critical threshold (default 600).
    #[arg(long)]
    max_lines: Option<usize>,
    /// Soft byte-size warning threshold (e.g. 25KB).
    #[arg(long)]
    warn_bytes: Option<String>,
    /// Hard byte-size critical threshold (e.g. 60KB).
    #[arg(long)]
    max_bytes: Option<String>,
    /// Include only paths matching glob(s) (repeatable or comma-separated).
    #[arg(long)]
    include: Vec<String>,
    /// Exclude paths matching glob(s) (repeatable or comma-separated).
    #[arg(long)]
    exclude: Vec<String>,
    /// Restrict to extension(s), e.g. --ext rs,ts.
    #[arg(long)]
    ext: Vec<String>,
    /// Restrict to language(s), e.g. --lang rust,python.
    #[arg(long)]
    lang: Vec<String>,
    /// Do not respect .gitignore / .ignore rules.
    #[arg(long)]
    no_gitignore: bool,
    /// Include hidden files and dotfiles.
    #[arg(long)]
    include_hidden: bool,
    /// Include binary files instead of skipping them.
    #[arg(long)]
    include_binary: bool,
    /// Sort metric: lines, code, bytes, path, ratio.
    #[arg(long)]
    sort: Option<String>,
    /// Sort ascending instead of descending.
    #[arg(long)]
    asc: bool,
    /// Show only files exceeding warning or critical thresholds.
    #[arg(long)]
    only_exceeded: bool,
    /// Limit number of files printed.
    #[arg(long, short = 'n')]
    limit: Option<usize>,
    /// Scan only files modified/untracked in Git working tree.
    #[arg(long)]
    changed: bool,
    /// Scan only files changed relative to a Git ref (e.g. origin/main).
    #[arg(long, value_name = "REF")]
    changed_ref: Option<String>,
    /// Scan only files currently staged in Git (`git diff --cached`), ideal for pre-commit hooks.
    #[arg(long)]
    staged: bool,
    /// Emit ultra-compact, token-efficient AI agent digest.
    #[arg(long)]
    ai: bool,
) -> Result<ScanReport, AppError> {
    let root = resolve_target_root(path.as_deref())?;
    let loaded = load_effective_config(ctx, &root, config.as_deref())?;
    let req = build_scan_request(
        root,
        loaded.value,
        ScanOverrides {
            metric,
            warn_lines,
            max_lines,
            warn_bytes,
            max_bytes,
            include,
            exclude,
            ext,
            lang,
            no_gitignore,
            include_hidden,
            include_binary,
            sort,
            asc,
            only_exceeded,
            limit,
            changed,
            changed_ref,
            staged,
        },
    )?;
    let data = run_analyzer(ctx, &req)?;
    Ok(ScanReport::from_data("Project Scan", data, ai))
}

/// CI threshold gate: exits 0 when clean, 1 when critical violations exist (or warnings with --strict).
#[action(id = "project.check", cli = "check", aliases = ["ci", "lint"])]
#[allow(clippy::too_many_arguments)]
pub async fn check_project(
    ctx: &AppContext,
    /// Target directory or file to check (defaults to current directory).
    #[arg(value_name = "PATH")]
    path: Option<String>,
    /// Explicit TOML config file layered on top of global & project configs.
    #[arg(long, value_name = "FILE")]
    config: Option<String>,
    /// Threshold line metric: `lines` (total, default) or `code` (non-blank, non-comment).
    #[arg(long)]
    metric: Option<String>,
    /// Soft line-count warning threshold.
    #[arg(long)]
    warn_lines: Option<usize>,
    /// Hard line-count critical threshold.
    #[arg(long)]
    max_lines: Option<usize>,
    /// Soft byte-size warning threshold (e.g. 25KB).
    #[arg(long)]
    warn_bytes: Option<String>,
    /// Hard byte-size critical threshold (e.g. 60KB).
    #[arg(long)]
    max_bytes: Option<String>,
    /// Include only paths matching glob(s).
    #[arg(long)]
    include: Vec<String>,
    /// Exclude paths matching glob(s).
    #[arg(long)]
    exclude: Vec<String>,
    /// Restrict to extension(s).
    #[arg(long)]
    ext: Vec<String>,
    /// Restrict to language(s).
    #[arg(long)]
    lang: Vec<String>,
    /// Do not respect .gitignore rules.
    #[arg(long)]
    no_gitignore: bool,
    /// Treat warning-level findings as CI failures (exit 1).
    #[arg(long)]
    strict: bool,
    /// Check only files modified/untracked in Git working tree.
    #[arg(long)]
    changed: bool,
    /// Check only files changed relative to a Git ref.
    #[arg(long, value_name = "REF")]
    changed_ref: Option<String>,
    /// Check only files currently staged in Git (`git diff --cached`), ideal for pre-commit hooks.
    #[arg(long)]
    staged: bool,
    /// Emit ultra-compact, token-efficient AI agent digest.
    #[arg(long)]
    ai: bool,
) -> Result<CheckReport, AppError> {
    let root = resolve_target_root(path.as_deref())?;
    let loaded = load_effective_config(ctx, &root, config.as_deref())?;
    let req = build_scan_request(
        root,
        loaded.value,
        ScanOverrides {
            metric,
            warn_lines,
            max_lines,
            warn_bytes,
            max_bytes,
            include,
            exclude,
            ext,
            lang,
            no_gitignore,
            include_hidden: false,
            include_binary: false,
            sort: Some(String::from("ratio")),
            asc: false,
            only_exceeded: false,
            limit: None,
            changed,
            changed_ref,
            staged,
        },
    )?;
    let data = run_analyzer(ctx, &req)?;
    let report = CheckReport::from_scan(data, strict, ai);
    if let Some(gate) = ctx.service::<CheckGateStatus>() {
        gate.set_failed(!report.passed);
    }
    Ok(report)
}

/// Show the top N largest source files in the project.
#[action(id = "project.top", cli = "top")]
#[allow(clippy::too_many_arguments)]
pub async fn top_files(
    ctx: &AppContext,
    /// Number of largest files to display (default 15).
    #[arg(value_name = "N")]
    count: Option<usize>,
    /// Target directory to scan (defaults to current directory).
    #[arg(long, value_name = "PATH")]
    path: Option<String>,
    /// Explicit TOML config file.
    #[arg(long, value_name = "FILE")]
    config: Option<String>,
    /// Sort metric: lines, code, bytes, ratio (default lines).
    #[arg(long)]
    sort: Option<String>,
    /// Restrict to language(s).
    #[arg(long)]
    lang: Vec<String>,
    /// Restrict to extension(s).
    #[arg(long)]
    ext: Vec<String>,
    /// Emit ultra-compact AI agent digest.
    #[arg(long)]
    ai: bool,
) -> Result<ScanReport, AppError> {
    let limit = count.unwrap_or(15).max(1);
    let root = resolve_target_root(path.as_deref())?;
    let loaded = load_effective_config(ctx, &root, config.as_deref())?;
    let req = build_scan_request(
        root,
        loaded.value,
        ScanOverrides {
            lang,
            ext,
            sort,
            limit: Some(limit),
            ..ScanOverrides::default()
        },
    )?;
    let data = run_analyzer(ctx, &req)?;
    Ok(ScanReport::from_data(
        format!("Top {limit} Largest Files"),
        data,
        ai,
    ))
}
