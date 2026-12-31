//! `2 Hotspots` directory tree renderer.

use crate::config::format_bytes;
use crate::report::render_bar;
use crate::scanner::{DirHotspot, ScanData};
use nyrui::prelude::*;
use nyrui::ratatui::style::Style;
use std::collections::BTreeMap;

/// Renders the `2 Hotspots` view using an expandable [`TreeView<DirHotspot>`].
#[must_use]
pub fn render_hotspots_view(
    theme: &Theme,
    data: &ScanData,
    on_activate: Callback<SharedStr>,
) -> UiNode {
    if data.directories.is_empty() {
        return Panel::new()
            .title("Directory Hotspots")
            .variant(PanelVariant::Muted)
            .padding(Padding::all(1))
            .child(
                TextNode::new("No directories scanned.")
                    .style(Style::default().fg(theme.palette.fg_muted)),
            )
            .into_node();
    }

    let total_lines = data.summary.total_lines.max(1) as f64;
    let roots = build_hotspot_tree(&data.directories, total_lines);

    let tree = TreeView::new()
        .key("hotspots_tree")
        .roots(roots)
        .indent_width(2)
        .on_activate(on_activate);

    Panel::new()
        .title("Directory Hotspots")
        .title_right("←/→ collapse/expand · Enter: filter directory in Files")
        .variant(PanelVariant::Focused)
        .padding(Padding::symmetric(0, 1))
        .child(tree)
        .into_node()
}

fn build_hotspot_tree(dirs: &[DirHotspot], total_lines: f64) -> Vec<TreeNode<DirHotspot>> {
    let mut by_path: BTreeMap<&str, &DirHotspot> = BTreeMap::new();
    let mut children_map: BTreeMap<&str, Vec<&str>> = BTreeMap::new();

    for d in dirs {
        by_path.insert(d.path.as_str(), d);
        if d.path != "." {
            let parent = d.path.rsplit_once('/').map_or(".", |(p, _)| p);
            children_map
                .entry(parent)
                .or_default()
                .push(d.path.as_str());
        }
    }

    fn make_node(
        path: &str,
        by_path: &BTreeMap<&str, &DirHotspot>,
        children_map: &BTreeMap<&str, Vec<&str>>,
        total_lines: f64,
    ) -> Option<TreeNode<DirHotspot>> {
        let d = (*by_path.get(path)?).clone();
        let share = d.lines as f64 / total_lines;
        let bar = render_bar(share, 8);
        let display_name = if d.path == "." {
            String::from("./ (root)")
        } else {
            let leaf = d
                .path
                .rsplit_once('/')
                .map_or(d.path.as_str(), |(_, name)| name);
            format!("{leaf}/")
        };
        let label = format!(
            "{:<24} {:>4} files · {:>7}L · {:>9} · !{} ✗{} · {}",
            display_name,
            d.files,
            d.lines,
            format_bytes(d.bytes),
            d.warn_files,
            d.crit_files,
            bar,
        );
        let mut node = TreeNode::new(d.path.clone(), label, d.clone()).expanded(d.depth <= 1);
        if let Some(kids) = children_map.get(path) {
            let mut sorted_kids = kids.clone();
            sorted_kids.sort_by(|a, b| {
                let la = by_path.get(a).map_or(0, |x| x.lines);
                let lb = by_path.get(b).map_or(0, |x| x.lines);
                lb.cmp(&la).then_with(|| a.cmp(b))
            });
            for kid in sorted_kids {
                if let Some(child_node) = make_node(kid, by_path, children_map, total_lines) {
                    node = node.child(child_node);
                }
            }
        }
        Some(node)
    }

    match make_node(".", &by_path, &children_map, total_lines) {
        Some(root) => vec![root],
        None => Vec::new(),
    }
}
