//! Glob compilation, per-path override evaluation, threshold scoring, sorting, and aggregation.

use crate::config::{PathOverride, SortBy, ThresholdConfig};
use crate::metrics::FileMetrics;
use crate::scanner::types::{DirHotspot, FileFinding, LanguageSummary, Severity};
use globset::{Glob, GlobMatcher, GlobSet, GlobSetBuilder};
use nyrui::prelude::{AppError, ValidationErrors};
use std::collections::BTreeMap;

pub(crate) fn build_glob_set(patterns: &[String]) -> Result<GlobSet, AppError> {
    let mut builder = GlobSetBuilder::new();
    for pat in patterns {
        let trimmed = pat.trim();
        if trimmed.is_empty() {
            continue;
        }
        let glob = Glob::new(trimmed).map_err(|err| {
            let mut errs = ValidationErrors::new();
            errs.add("glob", format!("invalid glob `{trimmed}`: {err}"));
            AppError::validation(errs)
        })?;
        builder.add(glob);
    }
    builder
        .build()
        .map_err(|err| AppError::external(format!("failed to compile globs: {err}")))
}

pub(crate) fn compile_overrides(
    overrides: &[PathOverride],
) -> Result<Vec<(GlobMatcher, PathOverride)>, AppError> {
    let mut compiled = Vec::with_capacity(overrides.len());
    for ov in overrides {
        let glob = Glob::new(&ov.glob).map_err(|err| {
            let mut errs = ValidationErrors::new();
            errs.add("overrides", format!("invalid glob `{}`: {err}", ov.glob));
            AppError::validation(errs)
        })?;
        compiled.push((glob.compile_matcher(), ov.clone()));
    }
    Ok(compiled)
}

pub(crate) fn resolve_thresholds(
    rel_path: &str,
    base: &ThresholdConfig,
    overrides: &[(GlobMatcher, PathOverride)],
) -> (ThresholdConfig, Option<String>) {
    let mut eff = base.clone();
    let mut matched = None;
    for (matcher, ov) in overrides {
        if matcher.is_match(rel_path) {
            if let Some(v) = ov.warn_lines {
                eff.warn_lines = v;
            }
            if let Some(v) = ov.max_lines {
                eff.max_lines = v;
            }
            if let Some(v) = ov.warn_bytes {
                eff.warn_bytes = v;
            }
            if let Some(v) = ov.max_bytes {
                eff.max_bytes = v;
            }
            matched = Some(ov.glob.clone());
        }
    }
    (eff, matched)
}

pub(crate) fn evaluate_thresholds(
    metrics: &FileMetrics,
    thresholds: &ThresholdConfig,
) -> (Severity, Vec<String>, f64) {
    let mut severity = Severity::Ok;
    let mut exceeded = Vec::new();
    let mut max_ratio = 0.0_f64;

    if thresholds.max_lines > 0 {
        let r = metrics.lines as f64 / thresholds.max_lines as f64;
        if r > max_ratio {
            max_ratio = r;
        }
        if metrics.lines >= thresholds.max_lines {
            severity = Severity::Critical;
            exceeded.push(String::from("max_lines"));
        } else if thresholds.warn_lines > 0 && metrics.lines >= thresholds.warn_lines {
            severity = severity.max(Severity::Warning);
            exceeded.push(String::from("warn_lines"));
        }
    } else if thresholds.warn_lines > 0 {
        let r = metrics.lines as f64 / thresholds.warn_lines as f64;
        if r > max_ratio {
            max_ratio = r;
        }
        if metrics.lines >= thresholds.warn_lines {
            severity = severity.max(Severity::Warning);
            exceeded.push(String::from("warn_lines"));
        }
    }

    if thresholds.max_bytes > 0 {
        let r = metrics.bytes as f64 / thresholds.max_bytes as f64;
        if r > max_ratio {
            max_ratio = r;
        }
        if metrics.bytes >= thresholds.max_bytes {
            severity = Severity::Critical;
            exceeded.push(String::from("max_bytes"));
        } else if thresholds.warn_bytes > 0 && metrics.bytes >= thresholds.warn_bytes {
            severity = severity.max(Severity::Warning);
            exceeded.push(String::from("warn_bytes"));
        }
    } else if thresholds.warn_bytes > 0 {
        let r = metrics.bytes as f64 / thresholds.warn_bytes as f64;
        if r > max_ratio {
            max_ratio = r;
        }
        if metrics.bytes >= thresholds.warn_bytes {
            severity = severity.max(Severity::Warning);
            exceeded.push(String::from("warn_bytes"));
        }
    }

    let rounded_ratio = (max_ratio * 100.0).round() / 100.0;
    (severity, exceeded, rounded_ratio)
}

/// Sorts `findings` deterministically by `sort` and direction (`ascending`).
pub fn sort_findings(findings: &mut [FileFinding], sort: SortBy, ascending: bool) {
    findings.sort_by(|a, b| {
        let ord = match sort {
            SortBy::Lines => a.lines.cmp(&b.lines).then_with(|| a.bytes.cmp(&b.bytes)),
            SortBy::Code => a
                .code_lines
                .cmp(&b.code_lines)
                .then_with(|| a.lines.cmp(&b.lines)),
            SortBy::Bytes => a.bytes.cmp(&b.bytes).then_with(|| a.lines.cmp(&b.lines)),
            SortBy::Path => b.path.cmp(&a.path),
            SortBy::Ratio => a
                .ratio
                .total_cmp(&b.ratio)
                .then_with(|| a.lines.cmp(&b.lines)),
        };
        let directed = if ascending { ord } else { ord.reverse() };
        directed.then_with(|| a.path.cmp(&b.path))
    });
}

pub(crate) fn build_directory_hotspots(findings: &[FileFinding]) -> Vec<DirHotspot> {
    let mut map: BTreeMap<String, DirHotspot> = BTreeMap::new();

    for file in findings {
        let mut ancestors = vec![String::from(".")];
        let parts: Vec<&str> = file.path.split('/').collect();
        if parts.len() > 1 {
            let mut acc = String::new();
            for seg in &parts[..parts.len() - 1] {
                if !acc.is_empty() {
                    acc.push('/');
                }
                acc.push_str(seg);
                ancestors.push(acc.clone());
            }
        }

        for dir in ancestors {
            let depth = if dir == "." {
                0
            } else {
                dir.matches('/').count() + 1
            };
            let entry = map.entry(dir.clone()).or_insert_with(|| DirHotspot {
                path: dir,
                depth,
                files: 0,
                lines: 0,
                code_lines: 0,
                bytes: 0,
                warn_files: 0,
                crit_files: 0,
                worst_severity: Severity::Ok,
            });
            entry.files += 1;
            entry.lines += file.lines;
            entry.code_lines += file.code_lines;
            entry.bytes += file.bytes;
            match file.severity {
                Severity::Ok => {}
                Severity::Warning => entry.warn_files += 1,
                Severity::Critical => entry.crit_files += 1,
            }
            if file.severity > entry.worst_severity {
                entry.worst_severity = file.severity;
            }
        }
    }

    let mut dirs: Vec<DirHotspot> = map.into_values().collect();
    dirs.sort_by(|a, b| {
        a.depth
            .cmp(&b.depth)
            .then_with(|| b.lines.cmp(&a.lines))
            .then_with(|| a.path.cmp(&b.path))
    });
    dirs
}

pub(crate) fn build_language_summaries(findings: &[FileFinding]) -> Vec<LanguageSummary> {
    let mut map: BTreeMap<String, LanguageSummary> = BTreeMap::new();

    for file in findings {
        let entry = map
            .entry(file.language_id.clone())
            .or_insert_with(|| LanguageSummary {
                language: file.language.clone(),
                language_id: file.language_id.clone(),
                files: 0,
                lines: 0,
                code_lines: 0,
                bytes: 0,
                avg_lines: 0,
                max_file_lines: 0,
                largest_file: String::new(),
                exceeded_files: 0,
            });
        entry.files += 1;
        entry.lines += file.lines;
        entry.code_lines += file.code_lines;
        entry.bytes += file.bytes;
        if file.lines >= entry.max_file_lines {
            entry.max_file_lines = file.lines;
            entry.largest_file = file.path.clone();
        }
        if file.severity != Severity::Ok {
            entry.exceeded_files += 1;
        }
    }

    let mut list: Vec<LanguageSummary> = map
        .into_values()
        .map(|mut s| {
            s.avg_lines = s.lines.checked_div(s.files).unwrap_or(0);
            s
        })
        .collect();
    list.sort_by(|a, b| {
        b.lines
            .cmp(&a.lines)
            .then_with(|| a.language.cmp(&b.language))
    });
    list
}
