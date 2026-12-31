//! `4 Config` interactive `.nyscope.toml` editor renderer.

use crate::config::NyScopeConfig;
use crate::tui::config_form::ConfigEditorFields;
use nyrui::prelude::*;
use nyrui::ratatui::style::{Modifier, Style};
use std::path::Path;

/// Renders the `4 Config` view showing layered sources and editable `.nyscope.toml` fields.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn render_config_view(
    theme: &Theme,
    global_path: &Path,
    project_target: &Path,
    loaded_sources: &[ConfigSource],
    cfg: &NyScopeConfig,
    fields: &ConfigEditorFields,
    error_banner: Option<&str>,
    on_save_submit: Callback<String>,
) -> UiNode {
    let mut layers_col = Column::new().child_with(
        Constraint::Length(1),
        TextNode::new(format!(
            "Global config path: {}  (project target: {})",
            global_path.display(),
            project_target.display(),
        ))
        .style(Style::default().fg(theme.palette.fg_muted)),
    );

    if loaded_sources.is_empty() {
        layers_col = layers_col.child_with(
            Constraint::Length(1),
            TextNode::new("Active layers: built-in defaults (press Ctrl+S to save .nyscope.toml)")
                .style(Style::default().fg(theme.palette.info)),
        );
    } else {
        let summary: Vec<String> = loaded_sources
            .iter()
            .map(|s| format!("{:?}: {}", s.kind, s.path.display()))
            .collect();
        layers_col = layers_col.child_with(
            Constraint::Length(1),
            TextNode::new(format!("Active layers: {}", summary.join("  →  ")))
                .style(Style::default().fg(theme.palette.info)),
        );
    }

    let field_row = |label: &'static str,
                     key: &'static str,
                     binding: &FieldBinding<String>,
                     hint: &'static str| {
        Row::new()
            .child_with(
                Constraint::Length(18),
                TextNode::new(format!(" {label}")).style(
                    Style::default()
                        .fg(theme.palette.fg_primary)
                        .add_modifier(Modifier::BOLD),
                ),
            )
            .child_with(
                Constraint::Length(28),
                TextInput::new()
                    .key(key)
                    .field(binding.clone())
                    .placeholder(hint)
                    .bordered(false)
                    .on_submit(on_save_submit.clone()),
            )
            .child_with(
                Constraint::Min(10),
                TextNode::new(format!("  {hint}"))
                    .style(Style::default().fg(theme.palette.fg_muted)),
            )
    };

    let mut form = Column::new()
        .spacing(1)
        .child_with(
            Constraint::Length(1),
            field_row(
                "warn_lines",
                "cfg_warn_lines",
                &fields.warn_lines,
                "soft line limit (0 disables)",
            ),
        )
        .child_with(
            Constraint::Length(1),
            field_row(
                "max_lines",
                "cfg_max_lines",
                &fields.max_lines,
                "hard line limit (CI gate)",
            ),
        )
        .child_with(
            Constraint::Length(1),
            field_row(
                "warn_bytes",
                "cfg_warn_bytes",
                &fields.warn_bytes,
                "e.g. 25KB",
            ),
        )
        .child_with(
            Constraint::Length(1),
            field_row("max_bytes", "cfg_max_bytes", &fields.max_bytes, "e.g. 60KB"),
        )
        .child_with(
            Constraint::Length(1),
            field_row(
                "exclude globs",
                "cfg_exclude",
                &fields.exclude,
                "comma-separated globs",
            ),
        )
        .child_with(
            Constraint::Length(1),
            field_row(
                "languages",
                "cfg_languages",
                &fields.languages,
                "comma-separated, empty = all",
            ),
        );

    if let Some(err) = error_banner {
        form = form.child_with(
            Constraint::Length(1),
            TextNode::new(format!(" ✗ {err}")).style(
                Style::default()
                    .fg(theme.palette.danger)
                    .add_modifier(Modifier::BOLD),
            ),
        );
    }

    form = form.child_with(
        Constraint::Length(1),
        TextNode::new(format!(
            " Active [[overrides]]: {} rule(s) · Tab/Shift+Tab between fields · Ctrl+S / Enter saves `.nyscope.toml` & rescans",
            cfg.overrides.len()
        ))
        .style(Style::default().fg(theme.palette.accent)),
    );

    Panel::new()
        .title("Configuration & Thresholds (.nyscope.toml)")
        .title_right("Ctrl+C/V copy/paste · Ctrl+S save & rescan")
        .variant(PanelVariant::Focused)
        .padding(Padding::all(1))
        .child(
            Column::new()
                .spacing(1)
                .child_with(Constraint::Length(2), layers_col)
                .child_with(Constraint::Length(1), Divider::new())
                .child_with(Constraint::Min(10), form),
        )
        .into_node()
}
