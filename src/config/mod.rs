//! Layered TOML configuration for **NyScope** powered by [`nyrui::prelude::ConfigLoader`].
//!
//! Configuration merges automatically from lowest to highest precedence:
//! 1. Built-in defaults (`warn_lines = 300`, `max_lines = 600`, `warn_bytes = 25KB`, `max_bytes = 60KB`)
//! 2. Global user config (`~/.config/nyscope/config.toml`)
//! 3. Project-local config (`.nyscope.toml` or `nyscope.toml` in cwd or any ancestor directory)
//! 4. Explicit config path (`--config <PATH>` or `$NYSCOPE_CONFIG`)
//! 5. Per-command CLI flags

pub mod size;
pub mod store;
pub mod template;
pub mod theme;
pub mod types;
pub mod validate;

pub use size::{format_bytes, format_bytes_compact, parse_byte_size};
pub use store::{ConfigStore, ENV_CONFIG_PATH, load_layered_config};
pub use template::{
    render_project_config_toml, render_starter_global_toml, render_starter_project_toml,
};
pub use theme::{AppearanceConfig, ThemePalette};
pub use types::{
    DEFAULT_EXCLUDES, DEFAULT_MAX_BYTES, DEFAULT_MAX_LINES, DEFAULT_WARN_BYTES, DEFAULT_WARN_LINES,
    FilterConfig, NyScopeConfig, OutputConfig, PathOverride, SortBy, ThresholdConfig,
};
