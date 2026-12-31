//! Human-readable byte-size parsing, formatting, and serde helpers.

use serde::{Deserialize, Deserializer};

/// Parses a human-readable byte size string (e.g. `"25KB"`, `"1.5MB"`, `"60000"`) or integer.
pub fn parse_byte_size(raw: &str) -> Result<u64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(String::from("byte size cannot be empty"));
    }
    let upper = trimmed.to_ascii_uppercase();
    let (num_str, multiplier): (&str, f64) = if let Some(s) = upper.strip_suffix("GIB") {
        (s, 1024.0 * 1024.0 * 1024.0)
    } else if let Some(s) = upper.strip_suffix("GB") {
        (s, 1024.0 * 1024.0 * 1024.0)
    } else if let Some(s) = upper.strip_suffix("MIB") {
        (s, 1024.0 * 1024.0)
    } else if let Some(s) = upper.strip_suffix("MB") {
        (s, 1024.0 * 1024.0)
    } else if let Some(s) = upper.strip_suffix("KIB") {
        (s, 1024.0)
    } else if let Some(s) = upper.strip_suffix("KB") {
        (s, 1024.0)
    } else if let Some(s) = upper.strip_suffix('K') {
        (s, 1024.0)
    } else if let Some(s) = upper.strip_suffix('M') {
        (s, 1024.0 * 1024.0)
    } else if let Some(s) = upper.strip_suffix('G') {
        (s, 1024.0 * 1024.0 * 1024.0)
    } else if let Some(s) = upper.strip_suffix('B') {
        (s, 1.0)
    } else {
        (upper.as_str(), 1.0)
    };

    let cleaned = num_str.trim().replace('_', "");
    let value: f64 = cleaned.parse().map_err(|_| {
        format!("invalid byte size `{raw}` (use e.g. `25KB`, `60KB`, `1MB`, or bytes)")
    })?;
    if !value.is_finite() || value < 0.0 {
        return Err(format!("byte size `{raw}` must be non-negative"));
    }
    Ok((value * multiplier).round() as u64)
}

/// Formats a byte count into a concise human-readable string (e.g. `"25.0 KB"`, `"1.2 MB"`).
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Formats bytes for compact AI/TOML output (e.g. `"25KB"`, `"60KB"`).
#[must_use]
pub fn format_bytes_compact(bytes: u64) -> String {
    if bytes >= 1024 * 1024 && bytes % (1024 * 1024) == 0 {
        format!("{}MB", bytes / (1024 * 1024))
    } else if bytes >= 1024 && bytes % 1024 == 0 {
        format!("{}KB", bytes / 1024)
    } else if bytes >= 1024 {
        format!("{:.1}KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes}B")
    }
}

pub(crate) fn deserialize_byte_size<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ByteInput {
        Int(u64),
        Str(String),
    }

    match ByteInput::deserialize(deserializer)? {
        ByteInput::Int(v) => Ok(v),
        ByteInput::Str(s) => parse_byte_size(&s).map_err(serde::de::Error::custom),
    }
}

pub(crate) fn deserialize_opt_byte_size<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OptByteInput {
        Int(u64),
        Str(String),
    }

    match Option::<OptByteInput>::deserialize(deserializer)? {
        None => Ok(None),
        Some(OptByteInput::Int(v)) => Ok(Some(v)),
        Some(OptByteInput::Str(s)) => parse_byte_size(&s)
            .map(Some)
            .map_err(serde::de::Error::custom),
    }
}
