//! Enum types for threshold metrics and result sorting.

use serde::{Deserialize, Serialize};

/// Line-count metric evaluated against `warn_lines` and `max_lines`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThresholdMetric {
    /// Total lines including comments and blank lines (default).
    #[default]
    Lines,
    /// Non-blank, non-comment code lines (`code_lines`).
    Code,
}

impl ThresholdMetric {
    /// Parses a threshold metric string (`lines` or `code`).
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "lines" | "total" | "loc" => Ok(Self::Lines),
            "code" | "sloc" => Ok(Self::Code),
            other => Err(format!(
                "invalid threshold metric `{other}` (use `lines` or `code`)"
            )),
        }
    }

    /// Canonical lowercase identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lines => "lines",
            Self::Code => "code",
        }
    }
}

/// Result sort metric.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortBy {
    /// Total line count (default).
    #[default]
    Lines,
    /// Non-blank, non-comment code line count.
    Code,
    /// File size in bytes.
    Bytes,
    /// Relative path lexicographical order.
    Path,
    /// Ratio to configured threshold (`lines / max_lines` or `bytes / max_bytes`).
    Ratio,
}

impl SortBy {
    /// Parses a sort key string (`lines`, `code`, `bytes`, `size`, `path`, `ratio`).
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "lines" | "loc" => Ok(Self::Lines),
            "code" | "sloc" => Ok(Self::Code),
            "bytes" | "size" => Ok(Self::Bytes),
            "path" | "name" => Ok(Self::Path),
            "ratio" | "severity" | "over" => Ok(Self::Ratio),
            other => Err(format!(
                "invalid sort key `{other}` (use lines, code, bytes, path, or ratio)"
            )),
        }
    }

    /// Returns the next sort key in cycle order (used by TUI `s` shortcut).
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Lines => Self::Code,
            Self::Code => Self::Bytes,
            Self::Bytes => Self::Ratio,
            Self::Ratio => Self::Path,
            Self::Path => Self::Lines,
        }
    }

    /// Human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Lines => "Lines",
            Self::Code => "Code",
            Self::Bytes => "Size",
            Self::Path => "Path",
            Self::Ratio => "Ratio",
        }
    }
}
