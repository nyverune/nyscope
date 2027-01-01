//! Core data models emitted by [`crate::scanner::AnalyzerService`].

use crate::config::{NyScopeConfig, SortBy, ThresholdConfig};
use serde::Serialize;
use std::fmt;
use std::path::PathBuf;

/// Threshold evaluation status for a scanned file.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Within all configured warning and critical limits.
    #[default]
    Ok,
    /// Exceeded soft warning threshold (`warn_lines` or `warn_bytes`).
    Warning,
    /// Exceeded hard critical threshold (`max_lines` or `max_bytes`).
    Critical,
}

impl Severity {
    /// Compact icon badge (`✓`, `!`, `✗`).
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Ok => "✓",
            Self::Warning => "!",
            Self::Critical => "✗",
        }
    }

    /// Short uppercase tag for tables and AI digests.
    #[must_use]
    pub const fn short_tag(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Warning => "WARN",
            Self::Critical => "CRIT",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ok => f.write_str("ok"),
            Self::Warning => f.write_str("warning"),
            Self::Critical => f.write_str("critical"),
        }
    }
}

/// Complete analysis record for a single discovered file.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FileFinding {
    /// Repository-relative POSIX-style path (e.g. `"src/tui.rs"`).
    pub path: String,
    /// Detected language display name (e.g. `"Rust"`).
    pub language: String,
    /// Canonical lowercase language identifier (e.g. `"rust"`).
    pub language_id: String,
    /// Lowercase file extension without leading dot, if any.
    pub extension: String,
    /// Total line count.
    pub lines: usize,
    /// Non-blank, non-comment code lines.
    pub code_lines: usize,
    /// Blank lines.
    pub blank_lines: usize,
    /// Comment lines.
    pub comment_lines: usize,
    /// Size in bytes.
    pub bytes: u64,
    /// Longest line character length.
    pub longest_line_chars: usize,
    /// Evaluated threshold severity.
    pub severity: Severity,
    /// Rule names exceeded (e.g. `["max_lines", "warn_bytes"]`).
    pub exceeded: Vec<String>,
    /// Highest ratio relative to effective max/warn threshold (`1.0` = exactly at limit).
    pub ratio: f64,
    /// Effective thresholds applied to this file (after `[[overrides]]`).
    pub effective_thresholds: ThresholdConfig,
    /// Matching override glob label, if an `[[overrides]]` entry applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched_override: Option<String>,
    /// Net line delta (`added - removed`) when scoped via `--staged`, `--changed`, or `--changed-ref`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta_lines: Option<i64>,
}

/// Aggregated metrics for a directory in the project tree.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DirHotspot {
    /// Repository-relative directory path (`"."` for project root).
    pub path: String,
    /// Nesting depth (`0` for root, `1` for top-level directories).
    pub depth: usize,
    /// Total scanned files under this directory (recursive).
    pub files: usize,
    /// Total lines under this directory (recursive).
    pub lines: usize,
    /// Total code lines under this directory (recursive).
    pub code_lines: usize,
    /// Total bytes under this directory (recursive).
    pub bytes: u64,
    /// Count of warning-severity files under this directory.
    pub warn_files: usize,
    /// Count of critical-severity files under this directory.
    pub crit_files: usize,
    /// Worst severity among files inside this directory.
    pub worst_severity: Severity,
}

/// Aggregated metrics for a single programming language.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct LanguageSummary {
    /// Display name (e.g. `"Rust"`).
    pub language: String,
    /// Canonical lowercase id.
    pub language_id: String,
    /// Number of files of this language.
    pub files: usize,
    /// Total lines.
    pub lines: usize,
    /// Total code lines.
    pub code_lines: usize,
    /// Total bytes.
    pub bytes: u64,
    /// Average lines per file.
    pub avg_lines: usize,
    /// Largest file line count in this language.
    pub max_file_lines: usize,
    /// Path of the largest file in this language.
    pub largest_file: String,
    /// Number of files exceeding warning or critical thresholds.
    pub exceeded_files: usize,
}

/// Top-level aggregate counters for a scan.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct ScanSummary {
    /// Total files included after filtering.
    pub files_scanned: usize,
    /// Files within thresholds.
    pub files_ok: usize,
    /// Files at `Warning` severity.
    pub files_warn: usize,
    /// Files at `Critical` severity.
    pub files_crit: usize,
    /// Binary or unreadable files skipped during walk.
    pub files_skipped: usize,
    /// Sum of all lines across scanned files.
    pub total_lines: usize,
    /// Sum of code lines.
    pub total_code_lines: usize,
    /// Sum of blank lines.
    pub total_blank_lines: usize,
    /// Sum of comment lines.
    pub total_comment_lines: usize,
    /// Sum of bytes across scanned files.
    pub total_bytes: u64,
}

/// Runtime options passed to [`crate::scanner::AnalyzerService::scan`].
#[derive(Clone, Debug, Default)]
pub struct ScanRequest {
    /// Root directory (or single file) to analyze.
    pub root: PathBuf,
    /// Effective merged configuration (including CLI overrides).
    pub config: NyScopeConfig,
    /// Override sort key.
    pub sort: SortBy,
    /// Sort ascending instead of descending.
    pub ascending: bool,
    /// Keep only files with `Severity::Warning | Severity::Critical`.
    pub only_exceeded: bool,
    /// Optional maximum number of findings returned in `files`.
    pub limit: Option<usize>,
    /// Optional Git diff/changed filter (`Some("")` = working tree + staged; `Some("main")` = vs ref).
    pub changed_ref: Option<String>,
    /// Scan only files staged in the Git index (`git diff --cached`), ideal for `pre-commit` hooks.
    pub staged_only: bool,
}

/// Complete output of [`crate::scanner::AnalyzerService::scan`].
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScanData {
    /// Canonicalized root directory scanned.
    pub root: String,
    /// Base thresholds configured for the scan.
    pub thresholds: ThresholdConfig,
    /// Aggregate project totals (computed across ALL matching files before `--limit`).
    pub summary: ScanSummary,
    /// Sorted (and optionally filtered/truncated) file findings.
    pub files: Vec<FileFinding>,
    /// Aggregated directory hotspots.
    pub directories: Vec<DirHotspot>,
    /// Aggregated per-language statistics.
    pub languages: Vec<LanguageSummary>,
}
