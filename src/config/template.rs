//! Starter and serialized `.nyscope.toml` template rendering.

use crate::config::size::format_bytes_compact;
use crate::config::types::NyScopeConfig;
use std::path::Path;

/// Generates a clean, well-documented starter `.nyscope.toml` tailored to `project_root`.
#[must_use]
pub fn render_starter_project_toml(project_root: &Path, cfg: &NyScopeConfig) -> String {
    let mut stack_excludes: Vec<&str> = Vec::new();
    if project_root.join("Cargo.toml").is_file() {
        stack_excludes.push("target/**");
    }
    if project_root.join("package.json").is_file() {
        stack_excludes.push("node_modules/**");
        stack_excludes.push("dist/**");
    }
    if project_root.join("pyproject.toml").is_file()
        || project_root.join("requirements.txt").is_file()
    {
        stack_excludes.push(".venv/**");
        stack_excludes.push("**/__pycache__/**");
    }
    if project_root.join("go.mod").is_file() {
        stack_excludes.push("vendor/**");
    }

    let mut out = String::new();
    out.push_str("# NyScope project configuration\n");
    out.push_str(
        "# File size is a signal, not a verdict — tune thresholds to fit your codebase.\n",
    );
    out.push_str("# Global defaults live in ~/.config/nyscope/config.toml; this file overrides them per project.\n\n");

    out.push_str("[thresholds]\n");
    out.push_str(&format!(
        "threshold_metric = \"{}\" # \"lines\" (total) or \"code\" (non-blank, non-comment)\n",
        cfg.thresholds.threshold_metric.as_str()
    ));
    out.push_str(&format!("warn_lines = {}\n", cfg.thresholds.warn_lines));
    out.push_str(&format!("max_lines = {}\n", cfg.thresholds.max_lines));
    out.push_str(&format!(
        "warn_bytes = \"{}\"\n",
        format_bytes_compact(cfg.thresholds.warn_bytes)
    ));
    out.push_str(&format!(
        "max_bytes = \"{}\"\n\n",
        format_bytes_compact(cfg.thresholds.max_bytes)
    ));

    out.push_str("[filters]\n");
    out.push_str(&format!(
        "respect_gitignore = {}\n",
        cfg.filters.respect_gitignore
    ));
    out.push_str("include = []\n");
    if !cfg.filters.exclude.is_empty() {
        let quoted: Vec<String> = cfg
            .filters
            .exclude
            .iter()
            .map(|e| format!("\"{}\"", e.replace('"', "\\\"")))
            .collect();
        out.push_str(&format!("exclude = [{}]\n", quoted.join(", ")));
    } else if !stack_excludes.is_empty() {
        let quoted: Vec<String> = stack_excludes.iter().map(|e| format!("\"{e}\"")).collect();
        out.push_str(&format!("exclude = [{}]\n", quoted.join(", ")));
    } else {
        out.push_str("exclude = [\"**/generated/**\"]\n");
    }
    out.push_str("extensions = []\n");
    out.push_str("languages = []\n\n");

    out.push_str("[output]\n");
    out.push_str(&format!(
        "sort = \"{}\"\n",
        cfg.output.sort.label().to_ascii_lowercase()
    ));
    out.push_str(&format!("ascending = {}\n", cfg.output.ascending));
    out.push_str(&format!("only_exceeded = {}\n\n", cfg.output.only_exceeded));

    out.push_str(
        "# Optional automatic CLI flags per subcommand & named presets (`nyscope -P ci check`):\n",
    );
    out.push_str("# [cli]\n");
    out.push_str("# check = [\"--strict\"]\n");
    out.push_str("# [profiles.ci]\n");
    out.push_str("# global = [\"--format\", \"json\"]\n");
    out.push_str("# check = [\"--strict\", \"--changed-ref\", \"origin/main\"]\n\n");

    out.push_str("# Optional per-path or per-language overrides.\n");
    out.push_str("# Note: raising warn_lines/max_lines scales warn_bytes/max_bytes proportionally unless set explicitly (use \"0\" to disable byte checks).\n");
    out.push_str("# [[overrides]]\n");
    out.push_str("# glob = \"**/tests/**\"\n");
    out.push_str("# warn_lines = 600\n");
    out.push_str("# max_lines = 1200\n");
    out.push_str("#\n");
    out.push_str("# [[overrides]]\n");
    out.push_str("# languages = [\"markdown\", \"terraform\"]\n");
    out.push_str("# threshold_metric = \"code\"\n");
    out.push_str("# warn_lines = 600\n");
    out
}

/// Generates a clean global `~/.config/nyscope/config.toml` starter template.
#[must_use]
pub fn render_starter_global_toml(cfg: &NyScopeConfig) -> String {
    let mut out = String::new();
    out.push_str("# NyScope global user configuration (~/.config/nyscope/config.toml)\n");
    out.push_str(
        "# Applied to all projects; per-project `.nyscope.toml` files override these values.\n\n",
    );

    out.push_str("[appearance]\n");
    out.push_str(&format!("theme = \"{}\"\n\n", cfg.appearance.theme));

    out.push_str("[thresholds]\n");
    out.push_str(&format!(
        "threshold_metric = \"{}\" # \"lines\" (total) or \"code\" (non-blank, non-comment)\n",
        cfg.thresholds.threshold_metric.as_str()
    ));
    out.push_str(&format!("warn_lines = {}\n", cfg.thresholds.warn_lines));
    out.push_str(&format!("max_lines = {}\n", cfg.thresholds.max_lines));
    out.push_str(&format!(
        "warn_bytes = \"{}\"\n",
        format_bytes_compact(cfg.thresholds.warn_bytes)
    ));
    out.push_str(&format!(
        "max_bytes = \"{}\"\n\n",
        format_bytes_compact(cfg.thresholds.max_bytes)
    ));

    out.push_str("[filters]\n");
    out.push_str(&format!(
        "respect_gitignore = {}\n",
        cfg.filters.respect_gitignore
    ));
    out.push_str("use_default_excludes = true\n");
    out.push_str("skip_binary = true\n");
    out.push_str("skip_hidden = true\n\n");

    out.push_str("[output]\n");
    out.push_str(&format!(
        "sort = \"{}\"\n",
        cfg.output.sort.label().to_ascii_lowercase()
    ));
    out.push_str(&format!("ascending = {}\n", cfg.output.ascending));
    out.push_str(&format!("only_exceeded = {}\n", cfg.output.only_exceeded));
    out
}

/// Renders a concise `.nyscope.toml` preserving active thresholds, filters, output, and overrides.
#[must_use]
pub fn render_project_config_toml(cfg: &NyScopeConfig) -> String {
    let mut out = render_starter_project_toml(Path::new("."), cfg);
    if !cfg.overrides.is_empty() {
        out.push('\n');
        for ov in &cfg.overrides {
            out.push_str("[[overrides]]\n");
            if !ov.glob.trim().is_empty() {
                out.push_str(&format!("glob = \"{}\"\n", ov.glob.replace('"', "\\\"")));
            }
            if !ov.languages.is_empty() {
                let langs: Vec<String> = ov
                    .languages
                    .iter()
                    .map(|l| format!("\"{}\"", l.replace('"', "\\\"")))
                    .collect();
                out.push_str(&format!("languages = [{}]\n", langs.join(", ")));
            }
            if let Some(m) = ov.threshold_metric {
                out.push_str(&format!("threshold_metric = \"{}\"\n", m.as_str()));
            }
            if let Some(w) = ov.warn_lines {
                out.push_str(&format!("warn_lines = {w}\n"));
            }
            if let Some(m) = ov.max_lines {
                out.push_str(&format!("max_lines = {m}\n"));
            }
            if let Some(w) = ov.warn_bytes {
                out.push_str(&format!("warn_bytes = \"{}\"\n", format_bytes_compact(w)));
            }
            if let Some(m) = ov.max_bytes {
                out.push_str(&format!("max_bytes = \"{}\"\n", format_bytes_compact(m)));
            }
            out.push('\n');
        }
    }
    out
}
