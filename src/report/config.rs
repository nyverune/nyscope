//! `InitResult` (`nyscope init`) and `ConfigView` (`nyscope config`).

use crate::config::{NyScopeConfig, format_bytes_compact};
use crate::report::style::{ANSI_BOLD, ANSI_INFO, ANSI_MUTED, ANSI_OK, ANSI_RESET, ANSI_VIOLET};
use nyrui::prelude::{CliOutput, ConfigLayerKind, ConfigSource};
use serde::Serialize;
use std::io::{self, Write};
use std::path::PathBuf;

/// Output payload for `nyscope init`.
#[derive(Clone, Debug, Serialize)]
pub struct InitResult {
    /// Stable JSON schema version (`1`).
    pub schema_version: u32,
    /// Path to the created `.nyscope.toml`.
    pub path: PathBuf,
    /// Whether an existing file was overwritten (`--force`).
    pub overwritten: bool,
}

impl CliOutput for InitResult {
    fn write_table(&self, writer: &mut dyn Write) -> io::Result<()> {
        let verb = if self.overwritten {
            "Overwrote"
        } else {
            "Created"
        };
        writeln!(
            writer,
            "{ANSI_OK}✓{ANSI_RESET} {verb} NyScope project config at {ANSI_BOLD}{}{ANSI_RESET}",
            self.path.display()
        )
    }

    fn write_plain(&self, writer: &mut dyn Write) -> io::Result<()> {
        writeln!(writer, "{}", self.path.display())
    }
}

/// Layer entry displayed in `nyscope config`.
#[derive(Clone, Debug, Serialize)]
pub struct ConfigLayerInfo {
    /// Layer kind (`"global"`, `"project"`, `"explicit"`).
    pub kind: String,
    /// Path on disk.
    pub path: PathBuf,
}

impl From<&ConfigSource> for ConfigLayerInfo {
    fn from(src: &ConfigSource) -> Self {
        let kind = match src.kind {
            ConfigLayerKind::Global => "global",
            ConfigLayerKind::Project => "project",
            ConfigLayerKind::Explicit => "explicit",
        };
        Self {
            kind: kind.to_string(),
            path: src.path.clone(),
        }
    }
}

/// Output payload for `nyscope config`.
#[derive(Clone, Debug, Serialize)]
pub struct ConfigView {
    /// Stable JSON schema version (`1`).
    pub schema_version: u32,
    /// Whether configuration passed semantic validation.
    pub valid: bool,
    /// Path where global config lives (`~/.config/nyscope/config.toml`).
    pub global_path: PathBuf,
    /// Discovered project config path, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_path: Option<PathBuf>,
    /// Loaded config layers in merge order (lowest -> highest precedence).
    pub layers: Vec<ConfigLayerInfo>,
    /// Effective merged [`NyScopeConfig`].
    pub config: NyScopeConfig,
}

impl CliOutput for ConfigView {
    fn write_table(&self, writer: &mut dyn Write) -> io::Result<()> {
        writeln!(
            writer,
            "{ANSI_BOLD}{ANSI_VIOLET}NyScope{ANSI_RESET} {ANSI_BOLD}Effective Configuration{ANSI_RESET}  {ANSI_OK}[VALID]{ANSI_RESET}\n"
        )?;
        writeln!(
            writer,
            "{ANSI_BOLD}Config Layers (lowest -> highest):{ANSI_RESET}"
        )?;
        if self.layers.is_empty() {
            writeln!(writer, "  {ANSI_MUTED}(built-in defaults only){ANSI_RESET}")?;
        } else {
            for layer in &self.layers {
                writeln!(
                    writer,
                    "  {ANSI_INFO}{:<8}{ANSI_RESET} {}",
                    layer.kind,
                    layer.path.display()
                )?;
            }
        }
        writeln!(
            writer,
            "  {ANSI_MUTED}global default path: {}{ANSI_RESET}\n",
            self.global_path.display()
        )?;

        let t = &self.config.thresholds;
        writeln!(writer, "{ANSI_BOLD}Thresholds:{ANSI_RESET}")?;
        writeln!(
            writer,
            "  metric = {} · warn_lines = {} · max_lines = {} · warn_bytes = {} · max_bytes = {}",
            t.threshold_metric.as_str(),
            t.warn_lines,
            t.max_lines,
            format_bytes_compact(t.warn_bytes),
            format_bytes_compact(t.max_bytes),
        )?;
        writeln!(
            writer,
            "  respect_gitignore = {} · skip_binary = {} · skip_hidden = {} · overrides = {}",
            self.config.filters.respect_gitignore,
            self.config.filters.skip_binary,
            self.config.filters.skip_hidden,
            self.config.overrides.len(),
        )?;
        writeln!(
            writer,
            "  theme = {} · default sort = {} ({})",
            self.config.appearance.theme,
            self.config.output.sort.label().to_ascii_lowercase(),
            if self.config.output.ascending {
                "asc"
            } else {
                "desc"
            },
        )?;
        if !self.config.cli.is_empty() || !self.config.profiles.is_empty() {
            let profile_names: Vec<&str> =
                self.config.profiles.keys().map(String::as_str).collect();
            let profiles_display = if profile_names.is_empty() {
                String::from("none")
            } else {
                profile_names.join(", ")
            };
            writeln!(
                writer,
                "  cli defaults = {} · profiles = [{}]",
                if self.config.cli.is_empty() {
                    "none"
                } else {
                    "configured"
                },
                profiles_display,
            )?;
        }
        Ok(())
    }

    fn write_plain(&self, writer: &mut dyn Write) -> io::Result<()> {
        let t = &self.config.thresholds;
        writeln!(writer, "valid\t{}", self.valid)?;
        writeln!(writer, "global_path\t{}", self.global_path.display())?;
        if let Some(p) = &self.project_path {
            writeln!(writer, "project_path\t{}", p.display())?;
        }
        writeln!(writer, "threshold_metric\t{}", t.threshold_metric.as_str())?;
        writeln!(writer, "warn_lines\t{}", t.warn_lines)?;
        writeln!(writer, "max_lines\t{}", t.max_lines)?;
        writeln!(writer, "warn_bytes\t{}", t.warn_bytes)?;
        writeln!(writer, "max_bytes\t{}", t.max_bytes)?;
        writeln!(writer, "overrides\t{}", self.config.overrides.len())?;
        writeln!(writer, "profiles\t{}", self.config.profiles.len())
    }
}
