//! `FileInspectReport` (`nyscope inspect <file>`).

use crate::config::{format_bytes, format_bytes_compact};
use crate::metrics::DeepFileDetails;
use crate::report::style::{
    ANSI_BOLD, ANSI_INFO, ANSI_MUTED, ANSI_RESET, ANSI_VIOLET, ANSI_WARN, format_exceeded_delta,
    render_bar, severity_ansi,
};
use crate::scanner::FileFinding;
use nyrui::prelude::CliOutput;
use serde::Serialize;
use std::io::{self, Write};

/// Output payload for `nyscope inspect <file>`.
#[derive(Clone, Debug, Serialize)]
pub struct FileInspectReport {
    /// Stable JSON schema version (`1`).
    pub schema_version: u32,
    /// Core threshold evaluation finding for this file.
    pub finding: FileFinding,
    /// Deep structural metrics & top-level outline.
    pub details: DeepFileDetails,
    /// Compact AI digest mode.
    #[serde(skip)]
    pub ai_mode: bool,
}

impl FileInspectReport {
    /// Renders an AI-friendly compact inspection summary with top-level section spans.
    #[must_use]
    pub fn to_ai_digest(&self) -> String {
        let f = &self.finding;
        let d = &self.details;
        let mut out = format!(
            "NYSCOPE_INSPECT {} {:.2}x {} {}L (code={} comment={} blank={}) {} max_line={} max_indent={} lines_gt120={} limits={}L/{}L,{}/{} ({})\n",
            f.severity.short_tag(),
            f.ratio,
            f.path,
            f.lines,
            f.code_lines,
            f.comment_lines,
            f.blank_lines,
            format_bytes_compact(f.bytes),
            f.longest_line_chars,
            d.max_indent_spaces,
            d.long_lines_over_120,
            f.effective_thresholds.warn_lines,
            f.effective_thresholds.max_lines,
            format_bytes_compact(f.effective_thresholds.warn_bytes),
            format_bytes_compact(f.effective_thresholds.max_bytes),
            format_exceeded_delta(f),
        );
        for sec in d.sections.iter().take(24) {
            out.push_str(&format!(
                "  L{:<5} {:>4}L  {}\n",
                sec.line, sec.span_lines, sec.label
            ));
        }
        if d.sections.len() > 24 {
            out.push_str(&format!(
                "  ... ({} more sections omitted)\n",
                d.sections.len() - 24
            ));
        }
        out
    }
}

impl CliOutput for FileInspectReport {
    fn write_table(&self, writer: &mut dyn Write) -> io::Result<()> {
        if self.ai_mode {
            return writer.write_all(self.to_ai_digest().as_bytes());
        }
        let f = &self.finding;
        let d = &self.details;
        let color = severity_ansi(f.severity);

        writeln!(
            writer,
            "{ANSI_BOLD}{ANSI_VIOLET}NyScope{ANSI_RESET} {ANSI_BOLD}File Inspector{ANSI_RESET}  {color}[{} {}]{ANSI_RESET}  {}",
            f.severity.icon(),
            f.severity.short_tag(),
            f.path
        )?;
        writeln!(
            writer,
            "{ANSI_MUTED}Language: {lang} · Signal: {color}{bar} {ratio:.2}x{ANSI_RESET}{ANSI_MUTED} ({delta}){ANSI_RESET}",
            lang = f.language,
            bar = render_bar(f.ratio, 10),
            ratio = f.ratio,
            delta = format_exceeded_delta(f),
        )?;
        writeln!(
            writer,
            "Lines: {ANSI_BOLD}{}{ANSI_RESET} (code {}, comment {}, blank {}) · Size: {ANSI_BOLD}{}{ANSI_RESET}",
            f.lines,
            f.code_lines,
            f.comment_lines,
            f.blank_lines,
            format_bytes(f.bytes),
        )?;
        writeln!(
            writer,
            "Longest line: {} chars · Lines >120 chars: {} · Max indent: {} spaces",
            f.longest_line_chars, d.long_lines_over_120, d.max_indent_spaces
        )?;
        writeln!(
            writer,
            "{ANSI_MUTED}Thresholds: warn={}L / max={}L · warn={} / max={}{}{ANSI_RESET}",
            f.effective_thresholds.warn_lines,
            f.effective_thresholds.max_lines,
            format_bytes_compact(f.effective_thresholds.warn_bytes),
            format_bytes_compact(f.effective_thresholds.max_bytes),
            f.matched_override
                .as_deref()
                .map_or_else(String::new, |g| format!(" (override `{g}`)")),
        )?;

        if !d.sections.is_empty() {
            writeln!(
                writer,
                "\n{ANSI_BOLD}Top-Level Outline (candidate split boundaries):{ANSI_RESET}"
            )?;
            for sec in d.sections.iter().take(24) {
                let span_color = if sec.span_lines >= 120 {
                    ANSI_WARN
                } else {
                    ANSI_MUTED
                };
                writeln!(
                    writer,
                    "  {ANSI_INFO}L{:<5}{ANSI_RESET}  {span_color}{:>4}L{ANSI_RESET}  {}",
                    sec.line, sec.span_lines, sec.label
                )?;
            }
            if d.sections.len() > 24 {
                writeln!(
                    writer,
                    "  {ANSI_MUTED}... and {} more sections{ANSI_RESET}",
                    d.sections.len() - 24
                )?;
            }
        }
        Ok(())
    }

    fn write_plain(&self, writer: &mut dyn Write) -> io::Result<()> {
        if self.ai_mode {
            return writer.write_all(self.to_ai_digest().as_bytes());
        }
        let f = &self.finding;
        writeln!(
            writer,
            "{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}",
            f.severity.short_tag(),
            f.path,
            f.lines,
            f.code_lines,
            f.comment_lines,
            f.blank_lines,
            f.ratio,
            self.details.max_indent_spaces,
            self.details.long_lines_over_120,
        )
    }
}
