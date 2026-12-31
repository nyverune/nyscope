//! Structured CLI & AI-ready report formatting for **NyScope**.
//!
//! Every report implements [`serde::Serialize`] and [`nyrui::prelude::CliOutput`]:
//! - `--format table` (TTY default): Crisp ANSI-styled tables with proportional ratio bars
//!   (`████░░░░`) and Nyverune semantic colors (automatically stripped by `nyrui-cli` when piped).
//! - `--format plain` (piped default): Clean tab-separated rows suited for `awk`/`grep`/`xargs`.
//! - `--format json`: Stable `schema_version = 1` machine-readable JSON.
//! - `--ai`: Ultra-compact, token-efficient digest designed specifically for LLM coding agents.

pub mod config;
pub mod inspect;
pub mod scan;
pub mod style;
pub mod views;

/// JSON schema version emitted by all structured NyScope reports.
pub const SCHEMA_VERSION: u32 = 1;

pub use config::{ConfigLayerInfo, ConfigView, InitResult};
pub use inspect::FileInspectReport;
pub use scan::{CheckReport, ScanReport};
pub use style::{format_ai_scan_digest, format_exceeded_delta, render_bar};
pub use views::{StatsReport, TreeReport};
