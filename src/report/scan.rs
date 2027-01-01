//! `ScanReport` (`nyscope scan` / `nyscope top`) and `CheckReport` (`nyscope check`).

use crate::config::ThresholdConfig;
use crate::report::SCHEMA_VERSION;
use crate::report::style::{
    ANSI_CRIT, ANSI_OK, ANSI_RESET, ANSI_WARN, format_ai_scan_digest, write_findings_plain,
    write_findings_table,
};
use crate::scanner::{FileFinding, ScanData, ScanSummary, Severity};
use nyrui::prelude::CliOutput;
use serde::Serialize;
use std::io::{self, Write};

/// Output payload for `nyscope scan` and `nyscope top`.
#[derive(Clone, Debug, Serialize)]
pub struct ScanReport {
    /// Stable JSON schema version (`1`).
    pub schema_version: u32,
    /// Report title (`"Project Scan"` or `"Top Largest Files"`).
    pub title: String,
    /// Scanned project root.
    pub root: String,
    /// Effective base thresholds.
    pub thresholds: ThresholdConfig,
    /// Aggregate project counters (computed before `--limit`).
    pub summary: ScanSummary,
    /// Matching file findings.
    pub files: Vec<FileFinding>,
    /// Whether `--ai` token-efficient digest mode was requested.
    #[serde(skip)]
    pub ai_mode: bool,
}

impl ScanReport {
    /// Builds a [`ScanReport`] from [`ScanData`].
    #[must_use]
    pub fn from_data(title: impl Into<String>, data: ScanData, ai_mode: bool) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            title: title.into(),
            root: data.root,
            thresholds: data.thresholds,
            summary: data.summary,
            files: data.files,
            ai_mode,
        }
    }

    fn as_scan_data(&self) -> ScanData {
        ScanData {
            root: self.root.clone(),
            thresholds: self.thresholds.clone(),
            summary: self.summary,
            files: self.files.clone(),
            directories: Vec::new(),
            languages: Vec::new(),
        }
    }
}

impl CliOutput for ScanReport {
    fn write_table(&self, writer: &mut dyn Write) -> io::Result<()> {
        if self.ai_mode {
            let digest = format_ai_scan_digest("NYSCOPE_SCAN", &self.as_scan_data(), None, None);
            return writer.write_all(digest.as_bytes());
        }
        write_findings_table(
            writer,
            &self.title,
            &self.as_scan_data(),
            None,
            Some("No matching files found."),
        )
    }

    fn write_plain(&self, writer: &mut dyn Write) -> io::Result<()> {
        if self.ai_mode {
            let digest = format_ai_scan_digest("NYSCOPE_SCAN", &self.as_scan_data(), None, None);
            return writer.write_all(digest.as_bytes());
        }
        write_findings_plain(writer, &self.files)
    }
}

/// Output payload for `nyscope check` (CI threshold gate).
#[derive(Clone, Debug, Serialize)]
pub struct CheckReport {
    /// Stable JSON schema version (`1`).
    pub schema_version: u32,
    /// `true` when all files satisfy the configured check policy.
    pub passed: bool,
    /// `true` when `--strict` treats `Warning` findings as failures.
    pub strict: bool,
    /// Scanned project root.
    pub root: String,
    /// Base thresholds used for evaluation.
    pub thresholds: ThresholdConfig,
    /// Full project summary counters.
    pub summary: ScanSummary,
    /// Files that exceeded thresholds (criticals and warnings).
    pub violations: Vec<FileFinding>,
    /// Whether `--ai` token-efficient digest mode was requested.
    #[serde(skip)]
    pub ai_mode: bool,
}

impl CheckReport {
    /// Constructs a [`CheckReport`] from a full [`ScanData`] scan.
    #[must_use]
    pub fn from_scan(data: ScanData, strict: bool, ai_mode: bool) -> Self {
        let passed = if strict {
            data.summary.files_crit == 0 && data.summary.files_warn == 0
        } else {
            data.summary.files_crit == 0
        };
        let violations: Vec<FileFinding> = data
            .files
            .into_iter()
            .filter(|f| f.severity != Severity::Ok)
            .collect();

        Self {
            schema_version: SCHEMA_VERSION,
            passed,
            strict,
            root: data.root,
            thresholds: data.thresholds,
            summary: data.summary,
            violations,
            ai_mode,
        }
    }

    fn as_scan_data(&self) -> ScanData {
        ScanData {
            root: self.root.clone(),
            thresholds: self.thresholds.clone(),
            summary: self.summary,
            files: self.violations.clone(),
            directories: Vec::new(),
            languages: Vec::new(),
        }
    }
}

impl CliOutput for CheckReport {
    fn write_table(&self, writer: &mut dyn Write) -> io::Result<()> {
        if self.ai_mode {
            let digest = format_ai_scan_digest(
                "NYSCOPE_CHECK",
                &self.as_scan_data(),
                Some(self.passed),
                Some(self.strict),
            );
            return writer.write_all(digest.as_bytes());
        }
        let badge = if self.passed {
            (ANSI_OK, "PASS")
        } else {
            (ANSI_CRIT, "FAIL")
        };
        write_findings_table(
            writer,
            "Threshold Check",
            &self.as_scan_data(),
            Some(badge),
            None,
        )?;
        if self.passed {
            if self.summary.files_warn > 0 && !self.strict {
                writeln!(
                    writer,
                    "\n{ANSI_WARN}! Check passed with {} warning(s) (pass --strict to fail on warnings).{ANSI_RESET}",
                    self.summary.files_warn
                )?;
            } else {
                writeln!(
                    writer,
                    "\n{ANSI_OK}✓ All {} scanned files are within thresholds.{ANSI_RESET}",
                    self.summary.files_scanned
                )?;
            }
        } else {
            writeln!(
                writer,
                "\n{ANSI_CRIT}✗ Threshold check failed: {} critical, {} warning file(s).{ANSI_RESET}",
                self.summary.files_crit, self.summary.files_warn
            )?;
        }
        Ok(())
    }

    fn write_plain(&self, writer: &mut dyn Write) -> io::Result<()> {
        if self.ai_mode {
            let digest = format_ai_scan_digest(
                "NYSCOPE_CHECK",
                &self.as_scan_data(),
                Some(self.passed),
                Some(self.strict),
            );
            return writer.write_all(digest.as_bytes());
        }
        writeln!(
            writer,
            "{}\t{}\t{}\t{}",
            if self.passed { "PASS" } else { "FAIL" },
            self.summary.files_scanned,
            self.summary.files_warn,
            self.summary.files_crit
        )?;
        write_findings_plain(writer, &self.violations)
    }
}
