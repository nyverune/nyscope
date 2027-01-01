//! Shared ANSI styling, proportional meter bars, AI compact digests, and findings table helpers.

use crate::config::{ThresholdMetric, format_bytes, format_bytes_compact};
use crate::scanner::{FileFinding, ScanData, Severity};
use std::io::{self, Write};

pub(crate) const ANSI_RESET: &str = "\x1b[0m";
pub(crate) const ANSI_BOLD: &str = "\x1b[1m";
pub(crate) const ANSI_VIOLET: &str = "\x1b[38;2;168;85;247m";
pub(crate) const ANSI_PINK: &str = "\x1b[38;2;255;92;184m";
pub(crate) const ANSI_MUTED: &str = "\x1b[38;2;139;130;151m";
pub(crate) const ANSI_CRIT: &str = "\x1b[38;2;255;92;114m";
pub(crate) const ANSI_WARN: &str = "\x1b[38;2;255;195;107m";
pub(crate) const ANSI_OK: &str = "\x1b[38;2;117;214;163m";
pub(crate) const ANSI_INFO: &str = "\x1b[38;2;114;183;255m";

pub(crate) fn severity_ansi(sev: Severity) -> &'static str {
    match sev {
        Severity::Ok => ANSI_OK,
        Severity::Warning => ANSI_WARN,
        Severity::Critical => ANSI_CRIT,
    }
}

/// Renders an 8-cell proportional meter bar (`████░░░░`) for ratio/share visualization.
#[must_use]
pub fn render_bar(ratio: f64, width: usize) -> String {
    let clamped = ratio.clamp(0.0, 1.0);
    let filled = ((clamped * width as f64).round() as usize).min(width);
    let empty = width.saturating_sub(filled);
    format!("{}{}", "█".repeat(filled), "░".repeat(empty))
}

/// Formats a concise delta string for an exceeded file (e.g. `"+247L"` or `"+14.2KB"`).
#[must_use]
pub fn format_exceeded_delta(f: &FileFinding) -> String {
    let mut parts = Vec::new();
    let eff = &f.effective_thresholds;
    let (counted, unit) = match eff.threshold_metric {
        ThresholdMetric::Lines => (f.lines, "L"),
        ThresholdMetric::Code => (f.code_lines, "L(code)"),
    };
    if eff.max_lines > 0 && counted >= eff.max_lines {
        parts.push(format!("+{}{unit}", counted - eff.max_lines));
    } else if eff.warn_lines > 0 && counted >= eff.warn_lines {
        parts.push(format!("+{}{unit} vs warn", counted - eff.warn_lines));
    }
    if eff.max_bytes > 0 && f.bytes >= eff.max_bytes {
        parts.push(format!(
            "+{}",
            format_bytes_compact(f.bytes - eff.max_bytes)
        ));
    } else if eff.warn_bytes > 0 && f.bytes >= eff.warn_bytes {
        parts.push(format!(
            "+{} vs warn",
            format_bytes_compact(f.bytes - eff.warn_bytes)
        ));
    }
    if parts.is_empty() {
        String::from("ok")
    } else {
        parts.join(", ")
    }
}

/// Formats a compact, token-efficient AI digest string for a [`ScanData`] result.
///
/// Used both by CLI `--ai` mode and by the TUI `y` ("Copy AI Digest") shortcut.
#[must_use]
pub fn format_ai_scan_digest(
    header_tag: &str,
    data: &ScanData,
    passed: Option<bool>,
    strict: Option<bool>,
) -> String {
    let mut out = String::new();
    let s = &data.summary;
    out.push_str(header_tag);
    if let Some(ok) = passed {
        out.push_str(if ok { " status=PASS" } else { " status=FAIL" });
    }
    if let Some(is_strict) = strict {
        out.push_str(if is_strict {
            " strict=true"
        } else {
            " strict=false"
        });
    }
    let metric_tag = if data.thresholds.threshold_metric == ThresholdMetric::Code {
        " metric=code"
    } else {
        ""
    };
    out.push_str(&format!(
        " root={} files={} ok={} warn={} crit={} lines={} bytes={} limits={}L/{}L,{}/{}{}\n",
        data.root,
        s.files_scanned,
        s.files_ok,
        s.files_warn,
        s.files_crit,
        s.total_lines,
        format_bytes_compact(s.total_bytes),
        data.thresholds.warn_lines,
        data.thresholds.max_lines,
        format_bytes_compact(data.thresholds.warn_bytes),
        format_bytes_compact(data.thresholds.max_bytes),
        metric_tag,
    ));

    for f in &data.files {
        let delta = format_exceeded_delta(f);
        let counted = match f.effective_thresholds.threshold_metric {
            ThresholdMetric::Lines => f.lines,
            ThresholdMetric::Code => f.code_lines,
        };
        let limit_lines = if f.effective_thresholds.max_lines > 0 {
            f.effective_thresholds.max_lines
        } else {
            f.effective_thresholds.warn_lines
        };
        let limit_bytes = if f.effective_thresholds.max_bytes > 0 {
            f.effective_thresholds.max_bytes
        } else {
            f.effective_thresholds.warn_bytes
        };
        let git_diff_tag = f
            .delta_lines
            .map_or_else(String::new, |d| format!(" diff={:+}L", d));
        out.push_str(&format!(
            "{} {:.2}x {}L/{}L {}/{} {} {} ({}){}\n",
            f.severity.short_tag(),
            f.ratio,
            counted,
            limit_lines,
            format_bytes_compact(f.bytes),
            format_bytes_compact(limit_bytes),
            f.language_id,
            f.path,
            delta,
            git_diff_tag,
        ));
    }

    if data.files.is_empty() {
        out.push_str("NONE matching files\n");
    }
    out
}

pub(crate) fn write_findings_table(
    writer: &mut dyn Write,
    title: &str,
    data: &ScanData,
    status_badge: Option<(&str, &str)>,
    empty_notice: Option<&str>,
) -> io::Result<()> {
    let s = &data.summary;
    write!(
        writer,
        "{ANSI_BOLD}{ANSI_VIOLET}NyScope{ANSI_RESET} {ANSI_BOLD}{title}{ANSI_RESET}"
    )?;
    if let Some((color, badge)) = status_badge {
        write!(writer, "  {ANSI_BOLD}{color}[{badge}]{ANSI_RESET}")?;
    }
    writeln!(writer, "  {ANSI_MUTED}root: {}{ANSI_RESET}", data.root)?;

    writeln!(
        writer,
        "{ANSI_MUTED}Scanned {files} files ({lines} lines, {size}) · {ok_c}{ok} ok{ANSI_RESET}{ANSI_MUTED} · {warn_c}{warn} warn{ANSI_RESET}{ANSI_MUTED} · {crit_c}{crit} crit{ANSI_RESET}{ANSI_MUTED} · limits: {wl}/{ml}L ({metric}), {wb}/{mb}{ANSI_RESET}",
        files = s.files_scanned,
        lines = s.total_lines,
        size = format_bytes(s.total_bytes),
        ok_c = ANSI_OK,
        ok = s.files_ok,
        warn_c = ANSI_WARN,
        warn = s.files_warn,
        crit_c = ANSI_CRIT,
        crit = s.files_crit,
        wl = data.thresholds.warn_lines,
        ml = data.thresholds.max_lines,
        metric = data.thresholds.threshold_metric.as_str(),
        wb = format_bytes_compact(data.thresholds.warn_bytes),
        mb = format_bytes_compact(data.thresholds.max_bytes),
    )?;

    if data.files.is_empty() {
        if let Some(msg) = empty_notice {
            writeln!(writer)?;
            writeln!(writer, "{ANSI_OK}✓ {msg}{ANSI_RESET}")?;
        }
        return Ok(());
    }
    writeln!(writer)?;

    let path_width = data
        .files
        .iter()
        .map(|f| f.path.chars().count())
        .max()
        .unwrap_or(12)
        .clamp(12, 48);

    let has_deltas = data.files.iter().any(|f| f.delta_lines.is_some());
    let delta_hdr = if has_deltas { "    DELTA" } else { "" };
    let rule_w = 6
        + 2
        + path_width
        + 2
        + 7
        + (if has_deltas { 9 } else { 0 })
        + 2
        + 7
        + 2
        + 9
        + 2
        + 10
        + 2
        + 14;
    writeln!(
        writer,
        "{ANSI_BOLD}{ANSI_MUTED}{:<6}  {:<path_width$}  {:>7}{delta_hdr}  {:>7}  {:>9}  {:<10}  {:<14}{ANSI_RESET}",
        "STATUS", "PATH", "LINES", "CODE", "SIZE", "LANG", "SIGNAL"
    )?;
    writeln!(writer, "{ANSI_MUTED}{}{ANSI_RESET}", "─".repeat(rule_w))?;

    for f in &data.files {
        let color = severity_ansi(f.severity);
        let badge = format!("{} {:<4}", f.severity.icon(), f.severity.short_tag());
        let bar = render_bar(f.ratio, 8);
        let display_path = truncate_left(&f.path, path_width);
        let display_lang = truncate_right(&f.language, 10);
        let delta_col = if has_deltas {
            let (dc, dt) = match f.delta_lines {
                Some(d) if d > 0 => (ANSI_WARN, format!("+{d}L")),
                Some(d) if d < 0 => (ANSI_OK, format!("{d}L")),
                Some(_) => (ANSI_MUTED, String::from("0L")),
                None => (ANSI_MUTED, String::from("-")),
            };
            format!("  {dc}{dt:>7}{ANSI_RESET}")
        } else {
            String::new()
        };
        writeln!(
            writer,
            "{color}{:<6}{ANSI_RESET}  {:<path_width$}  {:>7}{delta_col}  {ANSI_MUTED}{:>7}{ANSI_RESET}  {:>9}  {ANSI_INFO}{:<10}{ANSI_RESET}  {color}{bar} {:>4.2}x{ANSI_RESET}",
            badge,
            display_path,
            f.lines,
            f.code_lines,
            format_bytes(f.bytes),
            display_lang,
            f.ratio,
        )?;
    }

    Ok(())
}

pub(crate) fn write_findings_plain(
    writer: &mut dyn Write,
    files: &[FileFinding],
) -> io::Result<()> {
    for f in files {
        writeln!(
            writer,
            "{}\t{}\t{}\t{}\t{}\t{}\t{:.2}",
            f.severity.short_tag(),
            f.path,
            f.lines,
            f.code_lines,
            f.bytes,
            f.language_id,
            f.ratio,
        )?;
    }
    Ok(())
}

pub(crate) fn truncate_left(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let tail: String = s.chars().skip(count.saturating_sub(keep)).collect();
    format!("…{tail}")
}

pub(crate) fn truncate_right(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let head: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{head}…")
}
