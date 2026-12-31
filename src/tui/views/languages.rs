//! `3 Languages` breakdown table renderer.

use crate::config::format_bytes;
use crate::report::render_bar;
use crate::scanner::{LanguageSummary, ScanData};
use nyrui::prelude::*;
use nyrui::ratatui::style::Style;
use std::rc::Rc;

/// Renders the `3 Languages` breakdown table.
#[must_use]
pub fn render_languages_view(
    theme: &Theme,
    data: &ScanData,
    on_activate: Callback<usize>,
) -> UiNode {
    if data.languages.is_empty() {
        return Panel::new()
            .title("Language Breakdown")
            .variant(PanelVariant::Muted)
            .padding(Padding::all(1))
            .child(
                TextNode::new("No languages detected in this project.")
                    .style(Style::default().fg(theme.palette.fg_muted)),
            )
            .into_node();
    }

    let total_lines = data.summary.total_lines.max(1) as f64;
    let rows: Rc<[LanguageSummary]> = data.languages.clone().into();
    let table = DataTable::new(rows)
        .key("languages_table")
        .wrap_around(true)
        .column(
            TableColumn::new("lang", "LANGUAGE", Constraint::Length(16))
                .accessor(|l: &LanguageSummary| SharedStr::from(l.language.clone())),
        )
        .column(
            TableColumn::new("files", "FILES", Constraint::Length(7))
                .accessor(|l: &LanguageSummary| SharedStr::from(format!("{:>5}", l.files))),
        )
        .column(
            TableColumn::new("lines", "LINES", Constraint::Length(9))
                .accessor(|l: &LanguageSummary| SharedStr::from(format!("{:>7}", l.lines))),
        )
        .column(
            TableColumn::new("code", "CODE", Constraint::Length(9))
                .accessor(|l: &LanguageSummary| SharedStr::from(format!("{:>7}", l.code_lines))),
        )
        .column(
            TableColumn::new("size", "SIZE", Constraint::Length(10)).accessor(
                |l: &LanguageSummary| SharedStr::from(format!("{:>9}", format_bytes(l.bytes))),
            ),
        )
        .column(
            TableColumn::new("avg", "AVG L", Constraint::Length(7))
                .accessor(|l: &LanguageSummary| SharedStr::from(format!("{:>5}", l.avg_lines))),
        )
        .column(
            TableColumn::new("over", "OVER", Constraint::Length(6)).accessor(
                |l: &LanguageSummary| SharedStr::from(format!("{:>4}", l.exceeded_files)),
            ),
        )
        .column(
            TableColumn::new("share", "SHARE", Constraint::Length(16)).accessor(
                move |l: &LanguageSummary| {
                    let ratio = l.lines as f64 / total_lines;
                    SharedStr::from(format!("{} {:>4.1}%", render_bar(ratio, 8), ratio * 100.0))
                },
            ),
        )
        .column(
            TableColumn::new("largest", "LARGEST FILE", Constraint::Fill(1)).accessor(
                |l: &LanguageSummary| {
                    SharedStr::from(format!("{} ({}L)", l.largest_file, l.max_file_lines))
                },
            ),
        )
        .on_activate(on_activate);

    Panel::new()
        .title("Language Breakdown")
        .title_right("Enter: filter this language in Files")
        .variant(PanelVariant::Focused)
        .child(table)
        .into_node()
}
