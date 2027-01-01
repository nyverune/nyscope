//! Exploration & configuration actions (`tree`, `stats`, `inspect`, `init`, `config`).

use crate::actions::{
    ScanOverrides, build_scan_request, load_effective_config, resolve_target_root, run_analyzer,
};
use crate::config::{ConfigStore, SortBy, render_starter_global_toml, render_starter_project_toml};
use crate::lang::detect_language;
use crate::metrics::inspect_file_deep;
use crate::report::{
    ConfigLayerInfo, ConfigView, FileInspectReport, InitResult, SCHEMA_VERSION, StatsReport,
    TreeReport,
};
use crate::scanner::{FileFinding, ScanRequest, Severity};
use nyrui::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

/// Aggregate file counts, lines, size, and threshold hotspots by directory.
#[action(id = "project.tree", cli = "tree", aliases = ["dirs", "hotspots"])]
pub async fn directory_tree(
    ctx: &AppContext,
    /// Target directory to scan (defaults to current directory).
    #[arg(value_name = "PATH")]
    path: Option<String>,
    /// Explicit TOML config file.
    #[arg(long, value_name = "FILE")]
    config: Option<String>,
    /// Maximum directory depth to display (default 3).
    #[arg(long, default_value_t = 3)]
    depth: usize,
    /// Show only directories containing warning or critical files.
    #[arg(long)]
    over: bool,
    /// Restrict to language(s).
    #[arg(long)]
    lang: Vec<String>,
) -> Result<TreeReport, AppError> {
    let root = resolve_target_root(path.as_deref())?;
    let loaded = load_effective_config(ctx, &root, config.as_deref())?;
    let req = build_scan_request(
        root,
        loaded.value,
        ScanOverrides {
            lang,
            ..ScanOverrides::default()
        },
    )?;
    let data = run_analyzer(ctx, &req)?;
    let directories = data
        .directories
        .into_iter()
        .filter(|d| d.depth <= depth)
        .filter(|d| !over || d.warn_files > 0 || d.crit_files > 0)
        .collect();
    Ok(TreeReport {
        schema_version: SCHEMA_VERSION,
        root: data.root,
        max_depth: depth,
        summary: data.summary,
        directories,
    })
}

/// Summarize codebase size, lines, and threshold violations grouped by language.
#[action(id = "project.stats", cli = "stats", aliases = ["summary"])]
pub async fn language_stats(
    ctx: &AppContext,
    /// Target directory to scan (defaults to current directory).
    #[arg(value_name = "PATH")]
    path: Option<String>,
    /// Explicit TOML config file.
    #[arg(long, value_name = "FILE")]
    config: Option<String>,
    /// Scan only files modified in Git working tree.
    #[arg(long)]
    changed: bool,
) -> Result<StatsReport, AppError> {
    let root = resolve_target_root(path.as_deref())?;
    let loaded = load_effective_config(ctx, &root, config.as_deref())?;
    let req = build_scan_request(
        root,
        loaded.value,
        ScanOverrides {
            changed,
            ..ScanOverrides::default()
        },
    )?;
    let data = run_analyzer(ctx, &req)?;
    Ok(StatsReport {
        schema_version: SCHEMA_VERSION,
        root: data.root,
        summary: data.summary,
        languages: data.languages,
    })
}

/// Deeply inspect a single file (metrics, indentation depth, long lines, and top-level section outline).
#[action(id = "file.inspect", cli = "inspect", aliases = ["show"])]
pub async fn inspect_file(
    ctx: &AppContext,
    /// Path to the source file to inspect.
    #[arg(value_name = "FILE")]
    file: String,
    /// Explicit TOML config file.
    #[arg(long, value_name = "FILE")]
    config: Option<String>,
    /// Emit ultra-compact AI agent digest.
    #[arg(long)]
    ai: bool,
) -> Result<FileInspectReport, AppError> {
    let target = PathBuf::from(file.trim());
    if !target.is_file() {
        return Err(AppError::not_found(format!(
            "file `{}` does not exist or is not a regular file",
            target.display()
        )));
    }

    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let loaded = load_effective_config(ctx, parent, config.as_deref())?;
    let canonical = target.canonicalize().unwrap_or_else(|_| target.clone());
    let details = inspect_file_deep(&canonical).map_err(|err| {
        AppError::external(format!("failed to inspect `{}`: {err}", target.display()))
    })?;

    let mut cfg = loaded.value;
    cfg.filters.skip_binary = false;
    cfg.filters.skip_hidden = false;
    cfg.filters.respect_gitignore = false;
    cfg.filters.use_default_excludes = false;
    cfg.filters.include.clear();
    cfg.filters.exclude.clear();
    let req = ScanRequest {
        root: canonical.clone(),
        config: cfg,
        sort: SortBy::Lines,
        ascending: false,
        only_exceeded: false,
        limit: Some(1),
        changed_ref: None,
        staged_only: false,
    };
    let scan = run_analyzer(ctx, &req)?;
    let finding = scan.files.into_iter().next().unwrap_or_else(|| {
        let lang = detect_language(&canonical);
        FileFinding {
            path: target.display().to_string(),
            language: lang.name.to_string(),
            language_id: lang.id.to_string(),
            extension: canonical
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_default(),
            lines: details.metrics.lines,
            code_lines: details.metrics.code_lines,
            blank_lines: details.metrics.blank_lines,
            comment_lines: details.metrics.comment_lines,
            bytes: details.metrics.bytes,
            longest_line_chars: details.metrics.longest_line_chars,
            severity: Severity::Ok,
            exceeded: Vec::new(),
            ratio: 0.0,
            effective_thresholds: scan.thresholds,
            matched_override: None,
            delta_lines: None,
        }
    });

    Ok(FileInspectReport {
        schema_version: SCHEMA_VERSION,
        finding,
        details,
        ai_mode: ai,
    })
}

/// Generate a starter `.nyscope.toml` (or global `~/.config/nyscope/config.toml` with `--global`).
#[action(id = "config.init", cli = "init")]
pub async fn init_project_config(
    ctx: &AppContext,
    /// Project directory where `.nyscope.toml` will be created (defaults to current directory).
    #[arg(value_name = "DIR")]
    dir: Option<String>,
    /// Create the global user config (`~/.config/nyscope/config.toml`) instead of a project file.
    #[arg(long)]
    global: bool,
    /// Overwrite an existing configuration file.
    #[arg(long)]
    force: bool,
) -> Result<InitResult, AppError> {
    let root = resolve_target_root(dir.as_deref())?;
    let base_cfg = load_effective_config(ctx, &root, None)
        .map(|l| l.value)
        .unwrap_or_default();

    let (target, overwritten) = if global {
        if let Some(store) = ctx.service::<ConfigStore>() {
            store.init_global_config(&base_cfg, force)?
        } else {
            let path = ConfigLoader::new("nyscope").default_global_path();
            let existed = path.exists();
            if existed && !force {
                return Err(AppError::conflict(format!(
                    "`{}` already exists (pass --force to overwrite)",
                    path.display()
                )));
            }
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent).map_err(|err| {
                    AppError::external(format!("failed to create `{}`: {err}", parent.display()))
                })?;
            }
            fs::write(&path, render_starter_global_toml(&base_cfg)).map_err(|err| {
                AppError::external(format!("failed to write `{}`: {err}", path.display()))
            })?;
            (path, existed)
        }
    } else {
        let path = root.join(".nyscope.toml");
        let existed = path.exists();
        if existed && !force {
            return Err(AppError::conflict(format!(
                "`{}` already exists (pass --force to overwrite)",
                path.display()
            )));
        }
        fs::write(&path, render_starter_project_toml(&root, &base_cfg)).map_err(|err| {
            AppError::external(format!("failed to write `{}`: {err}", path.display()))
        })?;
        (path, existed)
    };

    Ok(InitResult {
        schema_version: SCHEMA_VERSION,
        path: target,
        overwritten,
    })
}

/// Show effective merged global + project configuration and validate its rules.
#[action(id = "config.show", cli = "config")]
pub async fn manage_config(
    ctx: &AppContext,
    /// Directory to resolve project `.nyscope.toml` from (defaults to current directory).
    #[arg(value_name = "DIR")]
    dir: Option<String>,
    /// Explicit TOML config file to layer & validate.
    #[arg(long, value_name = "FILE")]
    config: Option<String>,
    /// Validate configuration strictly (already enforced; retained for explicit CI readability).
    #[arg(long)]
    validate: bool,
) -> Result<ConfigView, AppError> {
    let _ = validate;
    let root = resolve_target_root(dir.as_deref())?;
    let loaded = load_effective_config(ctx, &root, config.as_deref())?;
    loaded.value.validate().map_err(AppError::validation)?;

    let global_path = ctx.service::<ConfigStore>().map_or_else(
        || ConfigLoader::new("nyscope").default_global_path(),
        ConfigStore::global_config_path,
    );
    let layers = loaded.sources.iter().map(ConfigLayerInfo::from).collect();

    Ok(ConfigView {
        schema_version: SCHEMA_VERSION,
        valid: true,
        global_path,
        project_path: loaded.project_path,
        layers,
        config: loaded.value,
    })
}
