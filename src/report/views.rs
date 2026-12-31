//! `TreeReport` (`nyscope tree`) and `StatsReport` (`nyscope stats`).

use crate::config::format_bytes;
use crate::report::style::{
    ANSI_BOLD, ANSI_CRIT, ANSI_INFO, ANSI_MUTED, ANSI_PINK, ANSI_RESET, ANSI_VIOLET, ANSI_WARN,
    render_bar, severity_ansi, truncate_right,
};
use crate::scanner::{DirHotspot, LanguageSummary, ScanSummary};
use nyrui::prelude::CliOutput;
use serde::Serialize;
use std::io::{self, Write};

/// Output payload for `nyscope tree` (directory hotspots).
#[derive(Clone, Debug, Serialize)]
pub struct TreeReport {
    /// Stable JSON schema version (`1`).
    pub schema_version: u32,
    /// Scanned project root.
    pub root: String,
    /// Maximum directory depth included.
    pub max_depth: usize,
    /// Full scan summary.
    pub summary: ScanSummary,
    /// Directory hotspot records.
    pub directories: Vec<DirHotspot>,
}

impl CliOutput for TreeReport {
    fn write_table(&self, writer: &mut dyn Write) -> io::Result<()> {
        writeln!(
            writer,
            "{ANSI_BOLD}{ANSI_VIOLET}NyScope{ANSI_RESET} {ANSI_BOLD}Directory Hotspots{ANSI_RESET}  {ANSI_MUTED}root: {} (depth <= {}){ANSI_RESET}\n",
            self.root, self.max_depth
        )?;
        if self.directories.is_empty() {
            writeln!(writer, "{ANSI_MUTED}No directories matched.{ANSI_RESET}")?;
            return Ok(());
        }

        let dir_width = self
            .directories
            .iter()
            .map(|d| d.path.chars().count() + d.depth * 2)
            .max()
            .unwrap_or(16)
            .clamp(16, 44);

        writeln!(
            writer,
            "{ANSI_BOLD}{ANSI_MUTED}{:<dir_width$}  {:>6}  {:>8}  {:>9}  {:>5}  {:>5}  {:<10}{ANSI_RESET}",
            "DIRECTORY", "FILES", "LINES", "SIZE", "WARN", "CRIT", "SHARE"
        )?;
        writeln!(
            writer,
            "{ANSI_MUTED}{}{ANSI_RESET}",
            "─".repeat(dir_width + 2 + 6 + 2 + 8 + 2 + 9 + 2 + 5 + 2 + 5 + 2 + 10)
        )?;

        let total_lines = self.summary.total_lines.max(1) as f64;
        for d in &self.directories {
            let indent = "  ".repeat(d.depth);
            let label = format!("{indent}{}", d.path);
            let display_dir = truncate_right(&label, dir_width);
            let share = d.lines as f64 / total_lines;
            let bar = render_bar(share, 8);
            let sev_color = severity_ansi(d.worst_severity);
            writeln!(
                writer,
                "{sev_color}{:<dir_width$}{ANSI_RESET}  {:>6}  {:>8}  {:>9}  {ANSI_WARN}{:>5}{ANSI_RESET}  {ANSI_CRIT}{:>5}{ANSI_RESET}  {ANSI_VIOLET}{bar}{ANSI_RESET}",
                display_dir,
                d.files,
                d.lines,
                format_bytes(d.bytes),
                d.warn_files,
                d.crit_files,
            )?;
        }
        Ok(())
    }

    fn write_plain(&self, writer: &mut dyn Write) -> io::Result<()> {
        for d in &self.directories {
            writeln!(
                writer,
                "{}\t{}\t{}\t{}\t{}\t{}",
                d.path, d.files, d.lines, d.bytes, d.warn_files, d.crit_files
            )?;
        }
        Ok(())
    }
}

/// Output payload for `nyscope stats` (language breakdown & project summary).
#[derive(Clone, Debug, Serialize)]
pub struct StatsReport {
    /// Stable JSON schema version (`1`).
    pub schema_version: u32,
    /// Scanned project root.
    pub root: String,
    /// Full project summary counters.
    pub summary: ScanSummary,
    /// Per-language breakdown sorted by total lines descending.
    pub languages: Vec<LanguageSummary>,
}

impl CliOutput for StatsReport {
    fn write_table(&self, writer: &mut dyn Write) -> io::Result<()> {
        let s = &self.summary;
        writeln!(
            writer,
            "{ANSI_BOLD}{ANSI_VIOLET}NyScope{ANSI_RESET} {ANSI_BOLD}Language & Project Stats{ANSI_RESET}  {ANSI_MUTED}root: {}{ANSI_RESET}",
            self.root
        )?;
        writeln!(
            writer,
            "{ANSI_MUTED}Total: {} files · {} lines ({} code, {} comment, {} blank) · {} · {} exceeded{ANSI_RESET}\n",
            s.files_scanned,
            s.total_lines,
            s.total_code_lines,
            s.total_comment_lines,
            s.total_blank_lines,
            format_bytes(s.total_bytes),
            s.files_warn + s.files_crit,
        )?;
        if self.languages.is_empty() {
            writeln!(writer, "{ANSI_MUTED}No source files scanned.{ANSI_RESET}")?;
            return Ok(());
        }

        writeln!(
            writer,
            "{ANSI_BOLD}{ANSI_MUTED}{:<14}  {:>6}  {:>8}  {:>8}  {:>9}  {:>6}  {:>6}  {:<14}{ANSI_RESET}",
            "LANGUAGE", "FILES", "LINES", "CODE", "SIZE", "AVG", "OVER", "SHARE"
        )?;
        writeln!(
            writer,
            "{ANSI_MUTED}{}{ANSI_RESET}",
            "─".repeat(14 + 2 + 6 + 2 + 8 + 2 + 8 + 2 + 9 + 2 + 6 + 2 + 6 + 2 + 14)
        )?;

        let total_lines = s.total_lines.max(1) as f64;
        for l in &self.languages {
            let pct = (l.lines as f64 / total_lines) * 100.0;
            let bar = render_bar(l.lines as f64 / total_lines, 8);
            let over_color = if l.exceeded_files > 0 {
                ANSI_WARN
            } else {
                ANSI_MUTED
            };
            writeln!(
                writer,
                "{ANSI_INFO}{:<14}{ANSI_RESET}  {:>6}  {:>8}  {ANSI_MUTED}{:>8}{ANSI_RESET}  {:>9}  {:>6}  {over_color}{:>6}{ANSI_RESET}  {ANSI_PINK}{bar}{ANSI_RESET} {:>4.1}%",
                truncate_right(&l.language, 14),
                l.files,
                l.lines,
                l.code_lines,
                format_bytes(l.bytes),
                l.avg_lines,
                l.exceeded_files,
                pct,
            )?;
        }
        Ok(())
    }

    fn write_plain(&self, writer: &mut dyn Write) -> io::Result<()> {
        for l in &self.languages {
            writeln!(
                writer,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                l.language_id,
                l.files,
                l.lines,
                l.code_lines,
                l.bytes,
                l.avg_lines,
                l.exceeded_files
            )?;
        }
        Ok(())
    }
}
