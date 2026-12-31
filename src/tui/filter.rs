//! Live `/` filter query parser and matcher for the Files table.

use crate::scanner::{FileFinding, Severity};

/// Evaluates whether `finding` matches the live `/` filter query.
///
/// Supports space-separated AND tokens:
/// - `>400` -> `finding.lines > 400`
/// - `<100` -> `finding.lines < 100`
/// - `lang:rust` -> language id/name matches
/// - `sev:crit` / `sev:warn` / `sev:ok` -> severity matches
/// - `.rs` -> extension matches
/// - any other token -> case-insensitive substring on `path` or `language`
#[must_use]
pub fn matches_live_filter(finding: &FileFinding, query: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }

    for token in trimmed.split_whitespace() {
        let lower = token.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix('>') {
            if let Ok(min_lines) = rest.parse::<usize>()
                && finding.lines <= min_lines
            {
                return false;
            }
        } else if let Some(rest) = lower.strip_prefix('<') {
            if let Ok(max_lines) = rest.parse::<usize>()
                && finding.lines >= max_lines
            {
                return false;
            }
        } else if let Some(lang) = lower.strip_prefix("lang:") {
            if !finding.language_id.eq_ignore_ascii_case(lang)
                && !finding.language.to_ascii_lowercase().contains(lang)
            {
                return false;
            }
        } else if let Some(sev) = lower.strip_prefix("sev:") {
            let matched = match sev {
                "crit" | "critical" | "err" | "error" => finding.severity == Severity::Critical,
                "warn" | "warning" => finding.severity == Severity::Warning,
                "ok" | "pass" => finding.severity == Severity::Ok,
                "over" | "exceeded" => finding.severity != Severity::Ok,
                _ => true,
            };
            if !matched {
                return false;
            }
        } else if let Some(ext) = lower.strip_prefix('.') {
            if !ext.is_empty() && !finding.extension.eq_ignore_ascii_case(ext) {
                return false;
            }
        } else {
            let path_hit = finding.path.to_ascii_lowercase().contains(&lower);
            let lang_hit = finding.language.to_ascii_lowercase().contains(&lower);
            if !path_hit && !lang_hit {
                return false;
            }
        }
    }

    true
}
