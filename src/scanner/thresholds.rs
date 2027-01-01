//! Threshold override compilation, proportional byte scaling, and file severity scoring.

use crate::config::{PathOverride, ThresholdConfig, ThresholdMetric};
use crate::lang::{LanguageSpec, language_matches_filter};
use crate::metrics::FileMetrics;
use crate::scanner::types::Severity;
use globset::{Glob, GlobMatcher};
use nyrui::prelude::{AppError, ValidationErrors};

pub(crate) struct CompiledOverride {
    glob: Option<GlobMatcher>,
    rule: PathOverride,
}

pub(crate) fn compile_overrides(
    overrides: &[PathOverride],
) -> Result<Vec<CompiledOverride>, AppError> {
    let mut compiled = Vec::with_capacity(overrides.len());
    for ov in overrides {
        let glob = if ov.glob.trim().is_empty() {
            None
        } else {
            let g = Glob::new(&ov.glob).map_err(|err| {
                let mut errs = ValidationErrors::new();
                errs.add("overrides", format!("invalid glob `{}`: {err}", ov.glob));
                AppError::validation(errs)
            })?;
            Some(g.compile_matcher())
        };
        compiled.push(CompiledOverride {
            glob,
            rule: ov.clone(),
        });
    }
    Ok(compiled)
}

fn scale_bytes_proportionally(base_bytes: u64, new_lines: usize, base_lines: usize) -> u64 {
    if base_bytes == 0 || base_lines == 0 || new_lines <= base_lines {
        return base_bytes;
    }
    let scaled = (u128::from(base_bytes) * (new_lines as u128)) / (base_lines as u128);
    u64::try_from(scaled).unwrap_or(u64::MAX)
}

fn format_override_label(ov: &PathOverride) -> String {
    let has_glob = !ov.glob.trim().is_empty();
    let has_langs = !ov.languages.is_empty();
    match (has_glob, has_langs) {
        (true, false) => ov.glob.clone(),
        (false, true) => format!("lang:{}", ov.languages.join(",")),
        (true, true) => format!("{} [lang:{}]", ov.glob, ov.languages.join(",")),
        (false, false) => String::from("override"),
    }
}

pub(crate) fn resolve_thresholds(
    rel_path: &str,
    lang: LanguageSpec,
    base: &ThresholdConfig,
    overrides: &[CompiledOverride],
) -> (ThresholdConfig, Option<String>) {
    let mut eff = base.clone();
    let mut matched = None;
    for compiled in overrides {
        let glob_ok = compiled.glob.as_ref().is_none_or(|m| m.is_match(rel_path));
        let lang_ok = compiled.rule.languages.is_empty()
            || compiled
                .rule
                .languages
                .iter()
                .any(|f| language_matches_filter(lang, f));
        if glob_ok && lang_ok {
            let ov = &compiled.rule;
            let prev_warn_lines = eff.warn_lines;
            let prev_max_lines = eff.max_lines;
            if let Some(m) = ov.threshold_metric {
                eff.threshold_metric = m;
            }
            if let Some(v) = ov.warn_lines {
                eff.warn_lines = v;
            }
            if let Some(v) = ov.max_lines {
                eff.max_lines = v;
            }
            if let Some(v) = ov.warn_bytes {
                eff.warn_bytes = v;
            } else if let Some(new_wl) = ov.warn_lines {
                eff.warn_bytes =
                    scale_bytes_proportionally(eff.warn_bytes, new_wl, prev_warn_lines);
            }
            if let Some(v) = ov.max_bytes {
                eff.max_bytes = v;
            } else if let Some(new_ml) = ov.max_lines {
                eff.max_bytes = scale_bytes_proportionally(eff.max_bytes, new_ml, prev_max_lines);
            }
            if eff.max_bytes > 0 && eff.warn_bytes > eff.max_bytes {
                eff.max_bytes = eff.warn_bytes;
            }
            matched = Some(format_override_label(ov));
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
    let counted_lines = match thresholds.threshold_metric {
        ThresholdMetric::Lines => metrics.lines,
        ThresholdMetric::Code => metrics.code_lines,
    };

    if thresholds.max_lines > 0 {
        let r = counted_lines as f64 / thresholds.max_lines as f64;
        if r > max_ratio {
            max_ratio = r;
        }
        if counted_lines >= thresholds.max_lines {
            severity = Severity::Critical;
            exceeded.push(String::from("max_lines"));
        } else if thresholds.warn_lines > 0 && counted_lines >= thresholds.warn_lines {
            severity = severity.max(Severity::Warning);
            exceeded.push(String::from("warn_lines"));
        }
    } else if thresholds.warn_lines > 0 {
        let r = counted_lines as f64 / thresholds.warn_lines as f64;
        if r > max_ratio {
            max_ratio = r;
        }
        if counted_lines >= thresholds.warn_lines {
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
