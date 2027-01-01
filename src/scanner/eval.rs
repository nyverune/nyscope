//! Glob compilation, sorting, and directory/language aggregation helpers.

use crate::config::SortBy;
use crate::scanner::types::{DirHotspot, FileFinding, LanguageSummary, Severity};
use globset::{Glob, GlobSet, GlobSetBuilder};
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
