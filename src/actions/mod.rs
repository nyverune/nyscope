//! Shared dual-interface `#[action]` definitions for **NyScope**.
//!
//! Every action executes identically whether invoked headlessly from the CLI (`nyscope scan`,
//! `nyscope check`, `nyscope top`, `nyscope tree`, `nyscope stats`, `nyscope inspect`,
//! `nyscope init`, `nyscope config`) or interactively from the TUI.

pub mod explore;
pub mod scan;

pub use explore::{
    DirectoryTree, DirectoryTreeInput, InitProjectConfig, InitProjectConfigInput, InspectFile,
    InspectFileInput, LanguageStats, LanguageStatsInput, ManageConfig, ManageConfigInput,
};
pub use scan::{
    CheckProject, CheckProjectInput, ScanProject, ScanProjectInput, TopFiles, TopFilesInput,
};

use crate::config::{ConfigStore, NyScopeConfig, SortBy, ThresholdMetric, parse_byte_size};
use crate::scanner::{AnalyzerService, ScanData, ScanRequest};
use nyrui::prelude::{AppContext, AppError, LoadedConfig, ValidationErrors};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Shared CI check status registered in [`AppContext`].
///
/// When `nyscope check` detects threshold violations, it sets `failed = true` and still returns
/// `Ok(CheckReport)` so `nyrui-cli` writes complete JSON/Table/Plain/AI output to `stdout`,
/// while the top-level runner translates the flag into process exit code `1`.
#[derive(Clone, Debug, Default)]
pub struct CheckGateStatus {
    failed: Arc<AtomicBool>,
}

impl CheckGateStatus {
    /// Creates a clean (passing) [`CheckGateStatus`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets the gate flag to passing (`false`).
    pub fn reset(&self) {
        self.failed.store(false, Ordering::SeqCst);
    }

    /// Marks the gate as failed (`true`) or passed (`false`).
    pub fn set_failed(&self, failed: bool) {
        self.failed.store(failed, Ordering::SeqCst);
    }

    /// Returns `true` if the most recent `check` action failed threshold gates.
    #[must_use]
    pub fn is_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
pub(crate) struct ScanOverrides {
    pub metric: Option<String>,
    pub warn_lines: Option<usize>,
    pub max_lines: Option<usize>,
    pub warn_bytes: Option<String>,
    pub max_bytes: Option<String>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub ext: Vec<String>,
    pub lang: Vec<String>,
    pub no_gitignore: bool,
    pub include_hidden: bool,
    pub include_binary: bool,
    pub sort: Option<String>,
    pub asc: bool,
    pub only_exceeded: bool,
    pub limit: Option<usize>,
    pub changed: bool,
    pub changed_ref: Option<String>,
    pub staged: bool,
}

pub(crate) fn resolve_target_root(path: Option<&str>) -> Result<PathBuf, AppError> {
    match path.map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) => Ok(PathBuf::from(p)),
        None => std::env::current_dir().map_err(|err| {
            AppError::external(format!("failed to determine current directory: {err}"))
        }),
    }
}

pub(crate) fn load_effective_config(
    ctx: &AppContext,
    start_dir: &Path,
    explicit_config: Option<&str>,
) -> Result<LoadedConfig<NyScopeConfig>, AppError> {
    let explicit = explicit_config
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let dir_for_config = if start_dir.is_file() {
        start_dir.parent().unwrap_or(start_dir)
    } else {
        start_dir
    };

    if let Some(store) = ctx.service::<ConfigStore>() {
        store.load_for(Some(dir_for_config), explicit.as_deref())
    } else {
        crate::config::load_layered_config(Some(dir_for_config), explicit.as_deref(), None)
    }
}

pub(crate) fn build_scan_request(
    root: PathBuf,
    mut cfg: NyScopeConfig,
    ov: ScanOverrides,
) -> Result<ScanRequest, AppError> {
    let mut errs = ValidationErrors::new();

    if let Some(ref raw_metric) = ov.metric {
        match ThresholdMetric::parse(raw_metric) {
            Ok(m) => cfg.thresholds.threshold_metric = m,
            Err(e) => errs.add("metric", e),
        }
    }
    if let Some(w) = ov.warn_lines {
        cfg.thresholds.warn_lines = w;
    }
    if let Some(m) = ov.max_lines {
        cfg.thresholds.max_lines = m;
    }
    if let Some(ref wb) = ov.warn_bytes {
        match parse_byte_size(wb) {
            Ok(v) => cfg.thresholds.warn_bytes = v,
            Err(e) => errs.add("warn_bytes", e),
        }
    }
    if let Some(ref mb) = ov.max_bytes {
        match parse_byte_size(mb) {
            Ok(v) => cfg.thresholds.max_bytes = v,
            Err(e) => errs.add("max_bytes", e),
        }
    }

    let sort = match ov.sort.as_deref() {
        Some(raw) => match SortBy::parse(raw) {
            Ok(s) => s,
            Err(e) => {
                errs.add("sort", e);
                cfg.output.sort
            }
        },
        None => cfg.output.sort,
    };

    if !ov.include.is_empty() {
        cfg.filters.include.extend(split_csv_list(&ov.include));
    }
    if !ov.exclude.is_empty() {
        cfg.filters.exclude.extend(split_csv_list(&ov.exclude));
    }
    if !ov.ext.is_empty() {
        cfg.filters.extensions = split_csv_list(&ov.ext);
    }
    if !ov.lang.is_empty() {
        cfg.filters.languages = split_csv_list(&ov.lang);
    }
    if ov.no_gitignore {
        cfg.filters.respect_gitignore = false;
    }
    if ov.include_hidden {
        cfg.filters.skip_hidden = false;
    }
    if ov.include_binary {
        cfg.filters.skip_binary = false;
    }

    if let Err(cfg_errs) = cfg.validate() {
        errs.merge(cfg_errs);
    }
    errs.into_result().map_err(AppError::validation)?;

    let changed_ref = if let Some(ref r) = ov.changed_ref {
        Some(r.trim().to_string())
    } else if ov.changed {
        Some(String::new())
    } else {
        None
    };

    Ok(ScanRequest {
        root,
        sort,
        ascending: ov.asc || cfg.output.ascending,
        only_exceeded: ov.only_exceeded || cfg.output.only_exceeded,
        limit: ov.limit,
        changed_ref,
        staged_only: ov.staged,
        config: cfg,
    })
}

fn split_csv_list(items: &[String]) -> Vec<String> {
    items
        .iter()
        .flat_map(|s| s.split(','))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect()
}

pub(crate) fn run_analyzer(ctx: &AppContext, req: &ScanRequest) -> Result<ScanData, AppError> {
    if let Some(svc) = ctx.service::<AnalyzerService>() {
        svc.scan(req)
    } else {
        AnalyzerService::new().scan(req)
    }
}
