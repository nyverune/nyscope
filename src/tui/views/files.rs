//! `1 Files` view renderer: live `/` filter bar, sortable `DataTable`, and bottom File Inspector.

use crate::config::{format_bytes, format_bytes_compact};
use crate::metrics::DeepFileDetails;
use crate::report::{format_exceeded_delta, render_bar};
use crate::scanner::FileFinding;
use crate::tui::views::severity_color;
use nyrui::prelude::*;
use nyrui::ratatui::style::{Modifier, Style};
use std::rc::Rc;

/// Renders the `1 Files` view: optional live `/` filter bar, sortable [`DataTable<FileFinding>`],
/// and bottom **File Inspector** structural outline card.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn render_files_view(
    theme: &Theme,
    rows: Rc<[FileFinding]>,
    selected_idx: usize,
    selected_finding: Option<&FileFinding>,
    deep_details: Option<&DeepFileDetails>,
    filter_open: bool,
    filter_query: &str,
    on_filter_change: Callback<String>,
    on_filter_submit: Callback<String>,
    on_select: Callback<usize>,
    on_activate: Callback<usize>,
) -> UiNode {
    let mut col = Column::new();

    if filter_open || !filter_query.is_empty() {
        let filter_row = Row::new()
            .child_with(
                Constraint::Length(9),
                TextNode::new(" Filter: ").style(
                    Style::default()
                        .fg(theme.palette.accent)
                        .add_modifier(Modifier::BOLD),
                ),
            )
            .child_with(
                Constraint::Min(20),
                TextInput::new()
                    .key("files_filter_input")
                    .value(filter_query.to_string())
                    .placeholder("substring, .rs, lang:rust, >300, sev:crit  (Esc to clear)")
                    .bordered(false)
                    .on_change(on_filter_change)
                    .on_submit(on_filter_submit),
            )
            .child_with(
                Constraint::Length(16),
                TextNode::new(format!(" {} match(es) ", rows.len()))
                    .style(Style::default().fg(theme.palette.fg_muted)),
            );
        col = col.child_with(Constraint::Length(1), filter_row);
    }

    let table_panel = if rows.is_empty() {
        Panel::new()
            .title("Files")
            .variant(PanelVariant::Muted)
            .padding(Padding::all(1))
            .child(
                TextNode::new("No files match the current filter / threshold settings.")
                    .style(Style::default().fg(theme.palette.fg_muted)),
            )
            .into_node()
    } else {
        let table = DataTable::new(rows)
            .key("files_table")
            .selected(selected_idx)
            .wrap_around(true)
            .column(
                TableColumn::new("status", "STATUS", Constraint::Length(8)).accessor(
                    |f: &FileFinding| {
                        SharedStr::from(format!("{} {}", f.severity.icon(), f.severity.short_tag()))
                    },
                ),
            )
            .column(
                TableColumn::new("path", "PATH", Constraint::Fill(1))
                    .accessor(|f: &FileFinding| SharedStr::from(f.path.clone())),
            )
            .column(
                TableColumn::new("lines", "LINES", Constraint::Length(8))
                    .accessor(|f: &FileFinding| SharedStr::from(format!("{:>6}", f.lines))),
            )
            .column(
                TableColumn::new("code", "CODE", Constraint::Length(8))
                    .accessor(|f: &FileFinding| SharedStr::from(format!("{:>6}", f.code_lines))),
            )
            .column(
                TableColumn::new("size", "SIZE", Constraint::Length(10)).accessor(
                    |f: &FileFinding| SharedStr::from(format!("{:>9}", format_bytes(f.bytes))),
                ),
            )
            .column(
                TableColumn::new("lang", "LANG", Constraint::Length(11))
                    .accessor(|f: &FileFinding| SharedStr::from(f.language.clone())),
            )
            .column(
                TableColumn::new("signal", "SIGNAL", Constraint::Length(15)).accessor(
                    |f: &FileFinding| {
                        SharedStr::from(format!("{} {:>4.2}x", render_bar(f.ratio, 8), f.ratio))
                    },
                ),
            )
            .on_select(on_select)
            .on_activate(on_activate);

        Panel::new()
            .title("Analyzed Files")
            .title_right("Enter/e: open · c: copy path · y: AI digest")
            .variant(PanelVariant::Focused)
            .child(table)
            .into_node()
    };

    let inspector = render_inspector_panel(theme, selected_finding, deep_details);

    col.child_with(Constraint::Min(8), table_panel)
        .child_with(Constraint::Length(9), inspector)
        .into_node()
}

fn render_inspector_panel(
    theme: &Theme,
    finding: Option<&FileFinding>,
    deep: Option<&DeepFileDetails>,
) -> UiNode {
    let Some(f) = finding else {
        return Panel::new()
            .title("File Inspector")
            .variant(PanelVariant::Muted)
            .padding(Padding::symmetric(0, 1))
            .child(
                TextNode::new("Select a file to inspect its line breakdown and top-level outline.")
                    .style(Style::default().fg(theme.palette.fg_muted)),
            )
            .into_node();
    };

    let sev_col = severity_color(f.severity, theme);
    let signal_line = Row::new()
        .child_with(
            Constraint::Min(10),
            TextNode::new(format!(
                "▸ {}  [{} {} · {:.2}x · {}]",
                f.path,
                f.severity.icon(),
                f.severity.short_tag(),
                f.ratio,
                format_exceeded_delta(f),
            ))
            .style(Style::default().fg(sev_col).add_modifier(Modifier::BOLD)),
        )
        .child_with(
            Constraint::Length(28),
            TextNode::new(format!(
                "limits: {}/{}L · {}/{}",
                f.effective_thresholds.warn_lines,
                f.effective_thresholds.max_lines,
                format_bytes_compact(f.effective_thresholds.warn_bytes),
                format_bytes_compact(f.effective_thresholds.max_bytes),
            ))
            .style(Style::default().fg(theme.palette.fg_muted)),
        );

    let metrics_text = if let Some(d) = deep {
        format!(
            "  Lines: {} (code {}, comment {}, blank {}) · Size: {} · Longest line: {}ch · >120ch: {} · Max indent: {}sp",
            f.lines,
            f.code_lines,
            f.comment_lines,
            f.blank_lines,
            format_bytes(f.bytes),
            f.longest_line_chars,
            d.long_lines_over_120,
            d.max_indent_spaces,
        )
    } else {
        format!(
            "  Lines: {} (code {}, comment {}, blank {}) · Size: {} · Longest line: {}ch",
            f.lines,
            f.code_lines,
            f.comment_lines,
            f.blank_lines,
            format_bytes(f.bytes),
            f.longest_line_chars,
        )
    };

    let mut body = Column::new()
        .child_with(Constraint::Length(1), signal_line)
        .child_with(
            Constraint::Length(1),
            TextNode::new(metrics_text).style(Style::default().fg(theme.palette.fg_primary)),
        );

    if let Some(ov) = &f.matched_override {
        body = body.child_with(
            Constraint::Length(1),
            TextNode::new(format!("  Override applied: `{ov}`"))
                .style(Style::default().fg(theme.palette.info)),
        );
    }

    if let Some(d) = deep
        && !d.sections.is_empty()
    {
        for sec in d.sections.iter().take(4) {
            body = body.child_with(
                Constraint::Length(1),
                TextNode::new(format!(
                    "  · L{} ({}L) {}",
                    sec.line, sec.span_lines, sec.label
                ))
                .style(Style::default().fg(theme.palette.fg_muted)),
            );
        }
    } else {
        body = body.child_with(
            Constraint::Length(1),
            TextNode::new("  Guiding principle: File size is a signal, not a verdict.")
                .style(Style::default().fg(theme.palette.fg_muted)),
        );
    }

    Panel::new()
        .title("File Inspector")
        .title_right(f.language.clone())
        .variant(PanelVariant::Default)
        .padding(Padding::symmetric(0, 1))
        .child(body)
        .into_node()
}
