//! Configuration schema structs, defaults, and semantic validation for **NyScope**.

use crate::config::cli_flags::CliDefaultsConfig;
pub use crate::config::enums::{SortBy, ThresholdMetric};
use crate::config::size::{deserialize_byte_size, deserialize_opt_byte_size};
use crate::config::theme::{AppearanceConfig, ThemePalette};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Default soft line-count warning threshold.
pub const DEFAULT_WARN_LINES: usize = 300;
/// Default hard line-count critical threshold.
pub const DEFAULT_MAX_LINES: usize = 600;
/// Default soft byte-size warning threshold (25 KiB).
pub const DEFAULT_WARN_BYTES: u64 = 25 * 1024;
/// Default hard byte-size critical threshold (60 KiB).
pub const DEFAULT_MAX_BYTES: u64 = 60 * 1024;

/// Built-in default exclusions for noisy dependencies, build outputs, and lockfiles.
pub const DEFAULT_EXCLUDES: &[&str] = &[
    "**/.git/**",
    "**/node_modules/**",
    "**/target/**",
    "**/dist/**",
    "**/build/**",
    "**/.next/**",
    "**/.nuxt/**",
    "**/__pycache__/**",
    "**/.venv/**",
    "**/venv/**",
    "**/vendor/**",
    "**/*.lock",
    "**/package-lock.json",
    "**/pnpm-lock.yaml",
    "**/yarn.lock",
    "**/Cargo.lock",
    "**/*.min.js",
    "**/*.min.css",
];

const fn default_warn_lines() -> usize {
    DEFAULT_WARN_LINES
}
const fn default_max_lines() -> usize {
    DEFAULT_MAX_LINES
}
const fn default_warn_bytes() -> u64 {
    DEFAULT_WARN_BYTES
}
const fn default_max_bytes() -> u64 {
    DEFAULT_MAX_BYTES
}
const fn default_true() -> bool {
    true
}

/// File-size and line-count thresholds under `[thresholds]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThresholdConfig {
    /// Metric evaluated against `warn_lines` / `max_lines` (`"lines"` or `"code"`).
    #[serde(default, alias = "metric")]
    pub threshold_metric: ThresholdMetric,
    /// Soft line-count threshold (`Warning`, `0` disables line warnings).
    #[serde(default = "default_warn_lines")]
    pub warn_lines: usize,
    /// Hard line-count threshold (`Critical`, `0` disables line errors).
    #[serde(default = "default_max_lines")]
    pub max_lines: usize,
    /// Soft byte-size threshold (`Warning`, `0` disables byte warnings).
    #[serde(
        default = "default_warn_bytes",
        deserialize_with = "deserialize_byte_size"
    )]
    pub warn_bytes: u64,
    /// Hard byte-size threshold (`Critical`, `0` disables byte errors).
    #[serde(
        default = "default_max_bytes",
        deserialize_with = "deserialize_byte_size"
    )]
    pub max_bytes: u64,
}

impl Default for ThresholdConfig {
    fn default() -> Self {
        Self {
            threshold_metric: ThresholdMetric::Lines,
            warn_lines: DEFAULT_WARN_LINES,
            max_lines: DEFAULT_MAX_LINES,
            warn_bytes: DEFAULT_WARN_BYTES,
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }
}

/// File discovery and filtering rules under `[filters]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterConfig {
    /// Respect `.gitignore`, `.ignore`, and `.nyscopeignore` files (default `true`).
    #[serde(default = "default_true")]
    pub respect_gitignore: bool,
    /// Include only paths matching at least one glob (empty = include all).
    #[serde(default)]
    pub include: Vec<String>,
    /// Exclude paths matching any glob (merged with built-in defaults unless disabled).
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Apply built-in excludes (`node_modules`, `target`, lockfiles, etc.; default `true`).
    #[serde(default = "default_true")]
    pub use_default_excludes: bool,
    /// Restrict scan to these file extensions (without leading dot, e.g. `["rs", "ts"]`).
    #[serde(default)]
    pub extensions: Vec<String>,
    /// Restrict scan to these languages (e.g. `["rust", "typescript"]`).
    #[serde(default)]
    pub languages: Vec<String>,
    /// Skip binary files detected via NUL bytes in the first 8 KiB (default `true`).
    #[serde(default = "default_true")]
    pub skip_binary: bool,
    /// Skip hidden files and dotfiles (default `true`).
    #[serde(default = "default_true")]
    pub skip_hidden: bool,
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            respect_gitignore: true,
            include: Vec::new(),
            exclude: Vec::new(),
            use_default_excludes: true,
            extensions: Vec::new(),
            languages: Vec::new(),
            skip_binary: true,
            skip_hidden: true,
        }
    }
}

/// Default output presentation preferences under `[output]`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputConfig {
    /// Default sort column.
    #[serde(default)]
    pub sort: SortBy,
    /// Sort ascending instead of descending (default `false` -> largest first).
    #[serde(default)]
    pub ascending: bool,
    /// Show only files exceeding warning/critical thresholds by default.
    #[serde(default)]
    pub only_exceeded: bool,
}

/// Per-path or per-language threshold override entry (`[[overrides]]` in `.nyscope.toml`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathOverride {
    /// Optional glob pattern matched against repository-relative paths (e.g. `"**/tests/**"`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub glob: String,
    /// Optional language filter list (e.g. `["markdown", "terraform", "vue"]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    /// Optional line-count metric override (`"lines"` or `"code"`).
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "metric")]
    pub threshold_metric: Option<ThresholdMetric>,
    /// Optional line warning override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warn_lines: Option<usize>,
    /// Optional line max override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_lines: Option<usize>,
    /// Optional byte warning override.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_opt_byte_size"
    )]
    pub warn_bytes: Option<u64>,
    /// Optional byte max override.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_opt_byte_size"
    )]
    pub max_bytes: Option<u64>,
}

/// Top-level merged **NyScope** configuration (`~/.config/nyscope/config.toml` + `.nyscope.toml`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NyScopeConfig {
    /// Visual theme preferences (`[appearance]`).
    #[serde(default)]
    pub appearance: AppearanceConfig,
    /// Optional Nyverune TrueColor palette overrides (`[theme]`).
    #[serde(default, skip_serializing_if = "ThemePalette::is_default")]
    pub theme: ThemePalette,
    /// File size and line thresholds (`[thresholds]`).
    #[serde(default)]
    pub thresholds: ThresholdConfig,
    /// Discovery & filtering rules (`[filters]`).
    #[serde(default)]
    pub filters: FilterConfig,
    /// Default sorting and presentation (`[output]`).
    #[serde(default)]
    pub output: OutputConfig,
    /// Per-glob threshold overrides (`[[overrides]]`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overrides: Vec<PathOverride>,
    /// Automatic CLI flags applied per subcommand (`[cli]`).
    #[serde(default, skip_serializing_if = "CliDefaultsConfig::is_empty")]
    pub cli: CliDefaultsConfig,
    /// Named CLI flag presets activated via `--profile <NAME>` / `-P <NAME>` (`[profiles.<name>]`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profiles: BTreeMap<String, CliDefaultsConfig>,
}
