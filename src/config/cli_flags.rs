//! Declarative `[cli]` default flags and named `[profiles.<name>]` schema & validation.

use nyrui::prelude::ValidationErrors;
use serde::{Deserialize, Serialize};

/// Environment variable selecting a named `[profiles.<name>]` preset.
pub const ENV_PROFILE: &str = "NYSCOPE_PROFILE";

/// Environment variable disabling automatic `[cli]` default flags when set to a truthy value.
pub const ENV_NO_DEFAULT_FLAGS: &str = "NYSCOPE_NO_DEFAULT_FLAGS";

pub(crate) const FORBIDDEN_CONFIG_FLAGS: &[&str] = &[
    "-h",
    "--help",
    "-V",
    "--version",
    "-P",
    "--profile",
    "--no-default-flags",
];

pub(crate) const REPEATABLE_FLAGS: &[&str] = &["--include", "--exclude", "--ext", "--lang"];

pub(crate) const VALUE_TAKING_FLAGS: &[&str] = &[
    "--config",
    "--format",
    "--warn-lines",
    "--max-lines",
    "--warn-bytes",
    "--max-bytes",
    "--include",
    "--exclude",
    "--ext",
    "--lang",
    "--sort",
    "--limit",
    "-n",
    "--changed-ref",
    "--path",
    "--depth",
];

/// Automatic CLI flags configured under `[cli]` or `[profiles.<name>]`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliDefaultsConfig {
    /// Flags applied to every analysis subcommand (`scan`, `check`, `top`, `tree`, `stats`, `inspect`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub global: Vec<String>,
    /// Flags applied automatically to `nyscope scan` (and aliases `s`, `ls`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scan: Vec<String>,
    /// Flags applied automatically to `nyscope check` (and aliases `ci`, `lint`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub check: Vec<String>,
    /// Flags applied automatically to `nyscope top`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub top: Vec<String>,
    /// Flags applied automatically to `nyscope tree` (and aliases `dirs`, `hotspots`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tree: Vec<String>,
    /// Flags applied automatically to `nyscope stats` (and alias `summary`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stats: Vec<String>,
    /// Flags applied automatically to `nyscope inspect` (and alias `show`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inspect: Vec<String>,
}

impl CliDefaultsConfig {
    /// Returns `true` if no automatic flags are configured in any slot.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.global.is_empty()
            && self.scan.is_empty()
            && self.check.is_empty()
            && self.top.is_empty()
            && self.tree.is_empty()
            && self.stats.is_empty()
            && self.inspect.is_empty()
    }

    /// Returns configured flags for a canonical subcommand name.
    #[must_use]
    pub fn flags_for(&self, canonical_subcmd: &str) -> &[String] {
        match canonical_subcmd {
            "scan" => &self.scan,
            "check" => &self.check,
            "top" => &self.top,
            "tree" => &self.tree,
            "stats" => &self.stats,
            "inspect" => &self.inspect,
            _ => &[],
        }
    }

    /// Validates all configured flag lists in this block.
    pub fn validate(&self, section: &'static str, errs: &mut ValidationErrors) {
        let slots = [
            ("global", &self.global),
            ("scan", &self.scan),
            ("check", &self.check),
            ("top", &self.top),
            ("tree", &self.tree),
            ("stats", &self.stats),
            ("inspect", &self.inspect),
        ];
        for (slot_name, list) in slots {
            validate_flag_list(section, slot_name, list, errs);
        }
    }
}

fn validate_flag_list(
    section: &'static str,
    slot_name: &str,
    list: &[String],
    errs: &mut ValidationErrors,
) {
    let mut expect_value = false;
    for (idx, raw) in list.iter().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            errs.add(
                section,
                format!("{slot_name}[{idx}] cannot be an empty argument"),
            );
            expect_value = false;
            continue;
        }
        if expect_value {
            expect_value = false;
            continue;
        }
        if !trimmed.starts_with('-') {
            errs.add(
                section,
                format!(
                    "{slot_name}[{idx}] (`{trimmed}`) must be a CLI flag starting with `-` (or a value for a preceding flag)"
                ),
            );
            continue;
        }
        let flag_name = trimmed.split_once('=').map_or(trimmed, |(k, _)| k);
        if FORBIDDEN_CONFIG_FLAGS.contains(&flag_name) {
            errs.add(
                section,
                format!("{slot_name}[{idx}] cannot inject meta flag `{flag_name}`"),
            );
            continue;
        }
        if !trimmed.contains('=') && VALUE_TAKING_FLAGS.contains(&flag_name) {
            expect_value = true;
        }
    }
    if expect_value {
        errs.add(
            section,
            format!("{slot_name} ends with a flag that expects a value"),
        );
    }
}

/// Maps a subcommand or any of its aliases onto its canonical name for `[cli]` / `[profiles]`.
#[must_use]
pub fn canonical_subcommand(raw: &str) -> Option<&'static str> {
    match raw {
        "scan" | "s" | "ls" => Some("scan"),
        "check" | "ci" | "lint" => Some("check"),
        "top" => Some("top"),
        "tree" | "dirs" | "hotspots" => Some("tree"),
        "stats" | "summary" => Some("stats"),
        "inspect" | "show" => Some("inspect"),
        _ => None,
    }
}
