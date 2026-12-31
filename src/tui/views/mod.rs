//! Modular view renderers for the **NyScope** TUI (Header + Tabs, Files + Inspector,
//! Hotspots TreeView, Languages DataTable, Config Editor, and StatusBar).

pub mod config;
pub mod files;
pub mod hotspots;
pub mod languages;

pub use config::render_config_view;
pub use files::render_files_view;
pub use hotspots::render_hotspots_view;
pub use languages::render_languages_view;

use crate::config::{SortBy, format_bytes};
use crate::scanner::{ScanData, Severity};
use crate::tui::state::{NyScopeRoute, ThemeMode};
use nyrui::prelude::*;
use nyrui::ratatui::style::{Color, Modifier, Style};

pub(crate) fn severity_color(sev: Severity, theme: &Theme) -> Color {
    match sev {
        Severity::Ok => theme.palette.success,
        Severity::Warning => theme.palette.warning,
        Severity::Critical => theme.palette.danger,
    }
}

/// Renders the compact Nyverune top header + view [`Tabs`] strip.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn render_header(
    theme: &Theme,
    theme_mode: ThemeMode,
    route: NyScopeRoute,
    data: &ScanData,
    sort: SortBy,
    ascending: bool,
    only_exceeded: bool,
    on_tab: Callback<usize>,
) -> UiNode {
    let s = &data.summary;
    let brand = Row::new()
        .child_with(
            Constraint::Length(10),
            TextNode::new(" ✦ NyScope").style(
                Style::default()
                    .fg(theme.palette.accent)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .child_with(
            Constraint::Min(10),
            TextNode::new(format!(" {} ", data.root))
                .style(Style::default().fg(theme.palette.fg_muted)),
        )
        .child_with(
            Constraint::Length(12),
            TextNode::new(format!(" ✓ {} ok ", s.files_ok))
                .style(Style::default().fg(theme.palette.success)),
        )
        .child_with(
            Constraint::Length(13),
            TextNode::new(format!(" ! {} warn ", s.files_warn))
                .style(Style::default().fg(theme.palette.warning)),
        )
        .child_with(
            Constraint::Length(13),
            TextNode::new(format!(" ✗ {} crit ", s.files_crit)).style(
                Style::default()
                    .fg(theme.palette.danger)
                    .add_modifier(Modifier::BOLD),
            ),
        )
        .child_with(
            Constraint::Length(13),
            TextNode::new(format!(" [{}]", theme_mode.label()))
                .style(Style::default().fg(theme.palette.info)),
        );

    let sort_arrow = if ascending { "↑" } else { "↓" };
    let mode_badge = if only_exceeded {
        "exceeded only"
    } else {
        "all files"
    };
    let meta = format!(
        "{} files · {}L · {} · sort:{}{} · {}",
        s.files_scanned,
        s.total_lines,
        format_bytes(s.total_bytes),
        sort.label().to_ascii_lowercase(),
        sort_arrow,
        mode_badge,
    );

    let tabs = Tabs::new()
        .key("nyscope_tabs")
        .push_tab(TabItem::new("files", "1 Files").badge(s.files_scanned.to_string()))
        .push_tab(TabItem::new("hotspots", "2 Hotspots").badge(data.directories.len().to_string()))
        .push_tab(TabItem::new("languages", "3 Languages").badge(data.languages.len().to_string()))
        .push_tab(TabItem::new("config", "4 Config"))
        .active(route.tab_index())
        .on_change(on_tab);

    let tab_row = Row::new().child_with(Constraint::Min(36), tabs).child_with(
        Constraint::Length(meta.chars().count() as u16 + 2),
        TextNode::new(format!(" {meta} ")).style(Style::default().fg(theme.palette.fg_muted)),
    );

    Column::new()
        .child_with(Constraint::Length(1), brand)
        .child_with(Constraint::Length(1), tab_row)
        .child_with(Constraint::Length(1), Divider::new())
        .into_node()
}

/// Renders the contextual bottom [`StatusBar`].
#[must_use]
pub fn render_status_bar(route: NyScopeRoute, status_message: &str, only_exceeded: bool) -> UiNode {
    let hints = match route {
        NyScopeRoute::Files => vec![
            KeyHint::new("/", "Filter"),
            KeyHint::new("s/S", "Sort"),
            KeyHint::new(
                "o",
                if only_exceeded {
                    "Show All"
                } else {
                    "Over Only"
                },
            ),
            KeyHint::new("Enter", "Open"),
            KeyHint::new("c", "Copy Path"),
            KeyHint::new("y", "AI Digest"),
            KeyHint::new("Ctrl+P", "Palette"),
            KeyHint::new("?", "Help"),
            KeyHint::new("q", "Quit"),
        ],
        NyScopeRoute::Hotspots => vec![
            KeyHint::new("←/→", "Fold"),
            KeyHint::new("Enter", "Filter Dir"),
            KeyHint::new("r", "Rescan"),
            KeyHint::new("y", "AI Digest"),
            KeyHint::new("Ctrl+P", "Palette"),
            KeyHint::new("?", "Help"),
            KeyHint::new("q", "Quit"),
        ],
        NyScopeRoute::Languages => vec![
            KeyHint::new("Enter", "Filter Lang"),
            KeyHint::new("r", "Rescan"),
            KeyHint::new("y", "AI Digest"),
            KeyHint::new("Ctrl+P", "Palette"),
            KeyHint::new("?", "Help"),
            KeyHint::new("q", "Quit"),
        ],
        NyScopeRoute::Config => vec![
            KeyHint::new("Tab", "Next Field"),
            KeyHint::new("Ctrl+S", "Save & Rescan"),
            KeyHint::new("Ctrl+C/V", "Copy/Paste"),
            KeyHint::new("Ctrl+T", "Theme"),
            KeyHint::new("Esc", "Back"),
            KeyHint::new("Ctrl+Q", "Quit"),
        ],
    };

    StatusBar::new()
        .hints(hints)
        .right(status_message.to_string())
        .into_node()
}
