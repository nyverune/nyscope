//! Extraction of wrapper flags (`--profile`/`-P`, `--no-default-flags`) and precedence-safe
//! injection of `[cli]` and `[profiles.<name>]` flags before `clap` parsing.

use crate::config::cli_flags::{
    ENV_NO_DEFAULT_FLAGS, ENV_PROFILE, REPEATABLE_FLAGS, VALUE_TAKING_FLAGS, canonical_subcommand,
};
use crate::config::types::NyScopeConfig;
use nyrui::prelude::{AppError, ValidationErrors};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::PathBuf;

/// Wrapper-level CLI flags extracted prior to `clap` dispatch.
#[derive(Clone, Debug)]
pub struct ExtractedWrapperArgs {
    /// Arguments remaining after removing `--profile`/`-P` and `--no-default-flags`.
    pub cleaned_args: Vec<OsString>,
    /// Selected named profile (`--profile <NAME>`, `-P <NAME>`, or `$NYSCOPE_PROFILE`).
    pub profile: Option<String>,
    /// Whether `--no-default-flags` or `$NYSCOPE_NO_DEFAULT_FLAGS` was set.
    pub no_default_flags: bool,
    /// Optional explicit `--config <FILE>` detected in arguments for early config loading.
    pub explicit_config: Option<PathBuf>,
    /// Optional positional target path detected after an analysis subcommand (for project discovery).
    pub target_hint: Option<PathBuf>,
}

/// Extracts `--profile`/`-P`, `--no-default-flags`, `--config`, and target directory hint.
pub fn extract_wrapper_args(raw_args: Vec<OsString>) -> Result<ExtractedWrapperArgs, AppError> {
    let mut cleaned = Vec::with_capacity(raw_args.len());
    let mut profile: Option<String> = None;
    let mut no_default_flags = env_flag_enabled(ENV_NO_DEFAULT_FLAGS);
    let mut explicit_config: Option<PathBuf> = None;
    let mut target_hint: Option<PathBuf> = None;

    let mut iter = raw_args.into_iter();
    if let Some(bin) = iter.next() {
        cleaned.push(bin);
    }

    let mut seen_subcmd: Option<&'static str> = None;
    let mut after_double_dash = false;
    let mut expecting_value_for: Option<String> = None;

    while let Some(arg) = iter.next() {
        let s = arg.to_string_lossy();
        if after_double_dash {
            cleaned.push(arg);
            continue;
        }
        if s == "--" {
            after_double_dash = true;
            cleaned.push(arg);
            continue;
        }
        if let Some(prev_flag) = expecting_value_for.take() {
            if prev_flag == "--config" {
                explicit_config = Some(PathBuf::from(s.as_ref()));
            } else if prev_flag == "--path" {
                target_hint = Some(PathBuf::from(s.as_ref()));
            }
            cleaned.push(arg);
            continue;
        }

        if s == "--no-default-flags" {
            no_default_flags = true;
            continue;
        }
        if s == "--profile" || s == "-P" {
            let Some(val) = iter.next() else {
                return Err(AppError::validation(ValidationErrors::new().with_error(
                    "profile",
                    "flag `--profile` / `-P` requires a profile name",
                )));
            };
            let name = val.to_string_lossy().trim().to_string();
            if name.is_empty() {
                return Err(AppError::validation(
                    ValidationErrors::new().with_error("profile", "profile name cannot be empty"),
                ));
            }
            profile = Some(name);
            continue;
        }
        if let Some(val) = s.strip_prefix("--profile=") {
            let name = val.trim().to_string();
            if name.is_empty() {
                return Err(AppError::validation(
                    ValidationErrors::new().with_error("profile", "profile name cannot be empty"),
                ));
            }
            profile = Some(name);
            continue;
        }

        if let Some(val) = s.strip_prefix("--config=") {
            explicit_config = Some(PathBuf::from(val));
            cleaned.push(arg);
            continue;
        }
        if let Some(val) = s.strip_prefix("--path=") {
            target_hint = Some(PathBuf::from(val));
            cleaned.push(arg);
            continue;
        }

        if s.starts_with('-') {
            if !s.contains('=') && VALUE_TAKING_FLAGS.contains(&s.as_ref()) {
                expecting_value_for = Some(s.into_owned());
            }
            cleaned.push(arg);
            continue;
        }

        if seen_subcmd.is_none() {
            seen_subcmd = canonical_subcommand(s.as_ref());
        } else if target_hint.is_none() && seen_subcmd != Some("top") {
            target_hint = Some(PathBuf::from(s.as_ref()));
        }
        cleaned.push(arg);
    }

    if profile.is_none()
        && !no_default_flags
        && let Ok(env_prof) = std::env::var(ENV_PROFILE)
    {
        let trimmed = env_prof.trim();
        if !trimmed.is_empty() {
            profile = Some(trimmed.to_string());
        }
    }

    Ok(ExtractedWrapperArgs {
        cleaned_args: cleaned,
        profile,
        no_default_flags,
        explicit_config,
        target_hint,
    })
}

/// Injects `[cli]` and optional `[profiles.<name>]` flags into `args` while letting explicit
/// user CLI flags override conflicting non-repeatable flags.
pub fn apply_configured_flags(
    args: Vec<OsString>,
    cfg: &NyScopeConfig,
    profile_name: Option<&str>,
    no_default_flags: bool,
) -> Result<Vec<OsString>, AppError> {
    if args.len() < 2 {
        return Ok(args);
    }
    let has_meta = args[1..].iter().any(|a| {
        let s = a.to_string_lossy();
        matches!(s.as_ref(), "-h" | "--help" | "-V" | "--version")
    });
    if has_meta {
        return Ok(args);
    }

    let subcmd_pos = args[1..]
        .iter()
        .position(|a| canonical_subcommand(&a.to_string_lossy()).is_some())
        .map(|i| i + 1);
    let Some(pos) = subcmd_pos else {
        return Ok(args);
    };
    let canonical = canonical_subcommand(&args[pos].to_string_lossy()).unwrap_or("scan");

    let selected_profile = match profile_name {
        Some(name) => {
            let Some(prof) = cfg.profiles.get(name) else {
                let avail: Vec<&str> = cfg.profiles.keys().map(String::as_str).collect();
                let hint = if avail.is_empty() {
                    String::from("no `[profiles.<name>]` defined in config")
                } else {
                    format!("available profiles: {}", avail.join(", "))
                };
                return Err(AppError::not_found(format!(
                    "profile `{name}` not found ({hint})"
                )));
            };
            Some(prof)
        }
        None => None,
    };

    // Track flags already explicitly passed by the user so CLI args always win.
    let mut claimed: HashSet<String> = collect_flag_keys(&args[1..]);

    // Highest to lowest precedence: profile subcmd -> profile global -> [cli] subcmd -> [cli] global.
    let mut layers: Vec<&[String]> = Vec::new();
    if let Some(prof) = selected_profile {
        layers.push(prof.flags_for(canonical));
        layers.push(&prof.global);
    }
    if !no_default_flags {
        layers.push(cfg.cli.flags_for(canonical));
        layers.push(&cfg.cli.global);
    }

    let mut injected: Vec<OsString> = Vec::new();
    for layer in layers {
        for (flag_key, group) in group_flag_tokens(layer) {
            let repeatable = REPEATABLE_FLAGS.contains(&flag_key.as_str());
            if !repeatable && claimed.contains(&flag_key) {
                continue;
            }
            claimed.insert(flag_key);
            injected.extend(group.into_iter().map(OsString::from));
        }
    }

    if injected.is_empty() {
        return Ok(args);
    }

    let mut out = Vec::with_capacity(args.len() + injected.len());
    out.extend_from_slice(&args[..=pos]);
    out.extend(injected);
    out.extend_from_slice(&args[pos + 1..]);
    Ok(out)
}

fn normalize_flag_key(raw: &str) -> String {
    let key = raw.split_once('=').map_or(raw, |(k, _)| k);
    match key {
        "-n" => String::from("--limit"),
        other => other.to_string(),
    }
}

fn collect_flag_keys(args: &[OsString]) -> HashSet<String> {
    let mut keys = HashSet::new();
    let mut skip_next = false;
    for arg in args {
        let s = arg.to_string_lossy();
        if s == "--" {
            break;
        }
        if skip_next {
            skip_next = false;
            continue;
        }
        if s.starts_with('-') {
            let flag = s.split_once('=').map_or(s.as_ref(), |(k, _)| k);
            keys.insert(normalize_flag_key(flag));
            if !s.contains('=') && VALUE_TAKING_FLAGS.contains(&flag) {
                skip_next = true;
            }
        }
    }
    keys
}

fn group_flag_tokens(tokens: &[String]) -> Vec<(String, Vec<String>)> {
    let mut groups = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let cur = tokens[i].trim();
        if cur.is_empty() {
            i += 1;
            continue;
        }
        let flag = cur.split_once('=').map_or(cur, |(k, _)| k);
        let key = normalize_flag_key(flag);
        if !cur.contains('=') && VALUE_TAKING_FLAGS.contains(&flag) && i + 1 < tokens.len() {
            groups.push((key, vec![cur.to_string(), tokens[i + 1].clone()]));
            i += 2;
        } else {
            groups.push((key, vec![cur.to_string()]));
            i += 1;
        }
    }
    groups
}

fn env_flag_enabled(var: &str) -> bool {
    std::env::var(var).is_ok_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}
