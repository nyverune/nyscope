//! Interactive `.nyscope.toml` threshold & filter form bindings and validation.

use crate::config::{NyScopeConfig, format_bytes_compact, parse_byte_size};
use nyrui::prelude::{FieldBinding, FieldState, SharedStr};

/// Interactive `.nyscope.toml` threshold & filter form fields (bound to [`nyrui::prelude::TextInput`]).
#[derive(Clone, Debug)]
pub struct ConfigEditorFields {
    /// `warn_lines` integer string.
    pub warn_lines: FieldBinding<String>,
    /// `max_lines` integer string.
    pub max_lines: FieldBinding<String>,
    /// `warn_bytes` human string (e.g. `"25KB"`).
    pub warn_bytes: FieldBinding<String>,
    /// `max_bytes` human string (e.g. `"60KB"`).
    pub max_bytes: FieldBinding<String>,
    /// Comma-separated exclude globs.
    pub exclude: FieldBinding<String>,
    /// Comma-separated language filters.
    pub languages: FieldBinding<String>,
}

impl ConfigEditorFields {
    /// Initializes editor fields from the active [`NyScopeConfig`].
    #[must_use]
    pub fn from_config(cfg: &NyScopeConfig) -> Self {
        Self {
            warn_lines: FieldBinding::new(FieldState::new(cfg.thresholds.warn_lines.to_string())),
            max_lines: FieldBinding::new(FieldState::new(cfg.thresholds.max_lines.to_string())),
            warn_bytes: FieldBinding::new(FieldState::new(format_bytes_compact(
                cfg.thresholds.warn_bytes,
            ))),
            max_bytes: FieldBinding::new(FieldState::new(format_bytes_compact(
                cfg.thresholds.max_bytes,
            ))),
            exclude: FieldBinding::new(FieldState::new(cfg.filters.exclude.join(", "))),
            languages: FieldBinding::new(FieldState::new(cfg.filters.languages.join(", "))),
        }
    }

    /// Validates all fields and builds an updated [`NyScopeConfig`] starting from `base`.
    pub fn build_config(&self, base: &NyScopeConfig) -> Result<NyScopeConfig, String> {
        let mut next = base.clone();
        let mut errs = Vec::new();

        let wl_str = self.warn_lines.value();
        let ml_str = self.max_lines.value();
        let wb_str = self.warn_bytes.value();
        let mb_str = self.max_bytes.value();

        self.warn_lines.borrow_mut().clear_errors();
        self.max_lines.borrow_mut().clear_errors();
        self.warn_bytes.borrow_mut().clear_errors();
        self.max_bytes.borrow_mut().clear_errors();
        self.exclude.borrow_mut().clear_errors();

        match wl_str.trim().parse::<usize>() {
            Ok(v) => next.thresholds.warn_lines = v,
            Err(_) => {
                let msg = "must be a non-negative integer";
                self.warn_lines
                    .borrow_mut()
                    .errors
                    .push(SharedStr::Static(msg));
                errs.push(format!("warn_lines: {msg}"));
            }
        }
        match ml_str.trim().parse::<usize>() {
            Ok(v) => next.thresholds.max_lines = v,
            Err(_) => {
                let msg = "must be a non-negative integer";
                self.max_lines
                    .borrow_mut()
                    .errors
                    .push(SharedStr::Static(msg));
                errs.push(format!("max_lines: {msg}"));
            }
        }
        match parse_byte_size(&wb_str) {
            Ok(v) => next.thresholds.warn_bytes = v,
            Err(e) => {
                self.warn_bytes
                    .borrow_mut()
                    .errors
                    .push(SharedStr::from(e.clone()));
                errs.push(format!("warn_bytes: {e}"));
            }
        }
        match parse_byte_size(&mb_str) {
            Ok(v) => next.thresholds.max_bytes = v,
            Err(e) => {
                self.max_bytes
                    .borrow_mut()
                    .errors
                    .push(SharedStr::from(e.clone()));
                errs.push(format!("max_bytes: {e}"));
            }
        }

        next.filters.exclude = self
            .exclude
            .value()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        next.filters.languages = self
            .languages
            .value()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();

        if !errs.is_empty() {
            return Err(errs.join(" · "));
        }
        if let Err(val_errs) = next.validate() {
            let mut summary = Vec::new();
            for (field, msgs) in &val_errs.field_errors {
                for msg in msgs {
                    match *field {
                        "warn_lines" => self.warn_lines.borrow_mut().errors.push(msg.clone()),
                        "warn_bytes" => self.warn_bytes.borrow_mut().errors.push(msg.clone()),
                        "exclude" => self.exclude.borrow_mut().errors.push(msg.clone()),
                        _ => {}
                    }
                    summary.push(format!("{field}: {msg}"));
                }
            }
            return Err(summary.join(" · "));
        }

        Ok(next)
    }
}
