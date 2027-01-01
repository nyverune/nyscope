//! Semantic validation rules for [`crate::config::NyScopeConfig`].

use crate::config::types::NyScopeConfig;
use nyrui::prelude::ValidationErrors;

impl NyScopeConfig {
    /// Validates semantic consistency (threshold ordering and glob compilation).
    pub fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errs = ValidationErrors::new();
        if self.thresholds.warn_lines > 0
            && self.thresholds.max_lines > 0
            && self.thresholds.warn_lines > self.thresholds.max_lines
        {
            errs.add(
                "warn_lines",
                format!(
                    "warn_lines ({}) cannot exceed max_lines ({})",
                    self.thresholds.warn_lines, self.thresholds.max_lines
                ),
            );
        }
        if self.thresholds.warn_bytes > 0
            && self.thresholds.max_bytes > 0
            && self.thresholds.warn_bytes > self.thresholds.max_bytes
        {
            errs.add(
                "warn_bytes",
                format!(
                    "warn_bytes ({}) cannot exceed max_bytes ({})",
                    self.thresholds.warn_bytes, self.thresholds.max_bytes
                ),
            );
        }
        for pat in &self.filters.include {
            if let Err(err) = globset::Glob::new(pat) {
                errs.add("include", format!("invalid include glob `{pat}`: {err}"));
            }
        }
        for pat in &self.filters.exclude {
            if let Err(err) = globset::Glob::new(pat) {
                errs.add("exclude", format!("invalid exclude glob `{pat}`: {err}"));
            }
        }
        for (idx, ov) in self.overrides.iter().enumerate() {
            let has_glob = !ov.glob.trim().is_empty();
            let has_langs = ov.languages.iter().any(|l| !l.trim().is_empty());
            if !has_glob && !has_langs {
                errs.add(
                    "overrides",
                    format!("override[{idx}] must specify at least `glob` or `languages`"),
                );
            }
            if has_glob && let Err(err) = globset::Glob::new(&ov.glob) {
                errs.add(
                    "overrides",
                    format!("invalid override[{idx}] glob `{}`: {err}", ov.glob),
                );
            }
            if let (Some(w), Some(m)) = (ov.warn_lines, ov.max_lines)
                && w > 0
                && m > 0
                && w > m
            {
                errs.add(
                    "overrides",
                    format!("override[{idx}] warn_lines ({w}) cannot exceed max_lines ({m})"),
                );
            }
            if let (Some(w), Some(m)) = (ov.warn_bytes, ov.max_bytes)
                && w > 0
                && m > 0
                && w > m
            {
                errs.add(
                    "overrides",
                    format!("override[{idx}] warn_bytes ({w}) cannot exceed max_bytes ({m})"),
                );
            }
        }
        self.cli.validate("cli", &mut errs);
        for (name, profile) in &self.profiles {
            if name.trim().is_empty() || name.chars().any(char::is_whitespace) {
                errs.add(
                    "profiles",
                    format!("invalid profile name `{name}` (cannot be empty or contain spaces)"),
                );
            }
            profile.validate("profiles", &mut errs);
        }
        errs.into_result()
    }
}
