//! High-speed project file discovery, glob/language filtering, Git `--changed` scoping,
//! per-path threshold override evaluation, directory hotspot rollup, and language stats.

pub mod eval;
pub mod git;
pub mod thresholds;
pub mod types;

pub use eval::sort_findings;
pub use types::{
    DirHotspot, FileFinding, LanguageSummary, ScanData, ScanRequest, ScanSummary, Severity,
};

use crate::config::DEFAULT_EXCLUDES;
use crate::lang::{detect_language, language_matches_filter};
use crate::metrics::measure_file;
use crate::scanner::eval::{build_directory_hotspots, build_glob_set, build_language_summaries};
use crate::scanner::git::{GitFileDeltas, collect_git_changed_files, collect_git_staged_files};
use crate::scanner::thresholds::{compile_overrides, evaluate_thresholds, resolve_thresholds};
use ignore::WalkBuilder;
use nyrui::prelude::AppError;
use std::path::{Path, PathBuf};

/// Filesystem analyzer service registered in [`nyrui::prelude::AppContext`].
#[derive(Clone, Debug, Default)]
pub struct AnalyzerService;

impl AnalyzerService {
    /// Creates a new [`AnalyzerService`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Scans `req.root` using `req.config`, computing file metrics, threshold severities,
    /// directory hotspots, and language statistics.
    pub fn scan(&self, req: &ScanRequest) -> Result<ScanData, AppError> {
        let root_path = if req.root.as_os_str().is_empty() {
            std::env::current_dir().map_err(|err| {
                AppError::external(format!("failed to determine current directory: {err}"))
            })?
        } else {
            req.root.clone()
        };

        if !root_path.exists() {
            return Err(AppError::not_found(format!(
                "path `{}` does not exist",
                root_path.display()
            )));
        }

        let canonical_root = root_path.canonicalize().unwrap_or(root_path);
        let include_set = build_glob_set(&req.config.filters.include)?;

        let mut exclude_patterns = Vec::new();
        if req.config.filters.use_default_excludes {
            exclude_patterns.extend(DEFAULT_EXCLUDES.iter().map(|s| (*s).to_string()));
        }
        exclude_patterns.extend(req.config.filters.exclude.iter().cloned());
        let exclude_set = build_glob_set(&exclude_patterns)?;

        let compiled_overrides = compile_overrides(&req.config.overrides)?;

        let changed_filter: Option<GitFileDeltas> = if req.staged_only {
            Some(collect_git_staged_files(&canonical_root)?)
        } else {
            match req.changed_ref.as_deref() {
                Some(git_ref) => Some(collect_git_changed_files(&canonical_root, git_ref)?),
                None => None,
            }
        };

        let ext_filters: Vec<String> = req
            .config
            .filters
            .extensions
            .iter()
            .map(|e| e.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect();

        let lang_filters: Vec<String> = req
            .config
            .filters
            .languages
            .iter()
            .map(|l| l.trim().to_ascii_lowercase())
            .filter(|l| !l.is_empty())
            .collect();

        let mut walker = WalkBuilder::new(&canonical_root);
        walker
            .hidden(req.config.filters.skip_hidden)
            .git_ignore(req.config.filters.respect_gitignore)
            .git_global(req.config.filters.respect_gitignore)
            .git_exclude(req.config.filters.respect_gitignore)
            .ignore(req.config.filters.respect_gitignore)
            .add_custom_ignore_filename(".nyscopeignore");

        let mut all_findings = Vec::new();
        let mut summary = ScanSummary::default();

        for entry_res in walker.build() {
            let Ok(entry) = entry_res else {
                summary.files_skipped += 1;
                continue;
            };
            let path = entry.path();
            if !entry.file_type().is_some_and(|ft| ft.is_file()) {
                continue;
            }

            let git_delta = if let Some(changed) = &changed_filter {
                let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
                let Some(entry_delta) = changed.get(&canon) else {
                    continue;
                };
                Some(*entry_delta)
            } else {
                None
            };

            let rel_path = compute_rel_path(path, &canonical_root);

            if !include_set.is_empty() && !include_set.is_match(&rel_path) {
                continue;
            }
            if !exclude_set.is_empty() && exclude_set.is_match(&rel_path) {
                continue;
            }

            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_default();

            if !ext_filters.is_empty() && !ext_filters.iter().any(|e| e == &extension) {
                continue;
            }

            let lang = detect_language(path);
            if !lang_filters.is_empty()
                && !lang_filters
                    .iter()
                    .any(|lf| language_matches_filter(lang, lf))
            {
                continue;
            }

            let measured = match measure_file(path, lang, req.config.filters.skip_binary) {
                Ok(Some(m)) => m,
                Ok(None) | Err(_) => {
                    summary.files_skipped += 1;
                    continue;
                }
            };

            let (effective, matched_override) =
                resolve_thresholds(&rel_path, lang, &req.config.thresholds, &compiled_overrides);
            let (severity, exceeded, ratio) = evaluate_thresholds(&measured, &effective);
            let delta_lines = git_delta.map(|d| d.unwrap_or(measured.lines as i64));

            summary.files_scanned += 1;
            match severity {
                Severity::Ok => summary.files_ok += 1,
                Severity::Warning => summary.files_warn += 1,
                Severity::Critical => summary.files_crit += 1,
            }
            summary.total_lines += measured.lines;
            summary.total_code_lines += measured.code_lines;
            summary.total_blank_lines += measured.blank_lines;
            summary.total_comment_lines += measured.comment_lines;
            summary.total_bytes += measured.bytes;

            all_findings.push(FileFinding {
                path: rel_path,
                language: lang.name.to_string(),
                language_id: lang.id.to_string(),
                extension,
                lines: measured.lines,
                code_lines: measured.code_lines,
                blank_lines: measured.blank_lines,
                comment_lines: measured.comment_lines,
                bytes: measured.bytes,
                longest_line_chars: measured.longest_line_chars,
                severity,
                exceeded,
                ratio,
                effective_thresholds: effective,
                matched_override,
                delta_lines,
            });
        }

        let directories = build_directory_hotspots(&all_findings);
        let languages = build_language_summaries(&all_findings);

        if req.only_exceeded {
            all_findings.retain(|f| f.severity != Severity::Ok);
        }

        sort_findings(&mut all_findings, req.sort, req.ascending);

        if let Some(limit) = req.limit {
            all_findings.truncate(limit);
        }

        Ok(ScanData {
            root: canonical_root.display().to_string(),
            thresholds: req.config.thresholds.clone(),
            summary,
            files: all_findings,
            directories,
            languages,
        })
    }
}

fn compute_rel_path(path: &Path, canonical_root: &Path) -> String {
    if canonical_root.is_file() {
        std::env::current_dir()
            .ok()
            .and_then(|cwd| cwd.canonicalize().ok())
            .and_then(|cwd| path.strip_prefix(&cwd).ok().map(Path::to_path_buf))
            .unwrap_or_else(|| {
                path.file_name()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| path.to_path_buf())
            })
            .to_string_lossy()
            .replace('\\', "/")
    } else {
        path.strip_prefix(canonical_root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }
}
