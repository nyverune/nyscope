//! First-run setup modal prompting the user to initialize `.nyscope.toml` and/or
//! global `~/.config/nyscope/config.toml` when no configuration files exist yet.

use nyrui::prelude::*;
use nyrui::ratatui::style::{Modifier, Style};

/// Action selected by the user inside [`FirstRunModal`].
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum FirstRunChoice {
    /// Create project-local `.nyscope.toml` in the scanned root directory.
    Project,
    /// Create global user config (`~/.config/nyscope/config.toml`).
    Global,
    /// Create both global `config.toml` and project `.nyscope.toml`.
    Both,
    /// Jump straight to the `4 Config` tab to tune thresholds before saving.
    Customize,
    /// Dismiss modal and continue with built-in defaults.
    Skip,
}

const CHOICES: &[(FirstRunChoice, &str, &str)] = &[
    (
        FirstRunChoice::Project,
        "[p]",
        "Create project `.nyscope.toml` in current workspace",
    ),
    (
        FirstRunChoice::Global,
        "[g]",
        "Create global `~/.config/nyscope/config.toml` defaults",
    ),
    (
        FirstRunChoice::Both,
        "[b]",
        "Create both global `config.toml` and project `.nyscope.toml`",
    ),
    (
        FirstRunChoice::Customize,
        "[c]",
        "Customize thresholds in the `4 Config` editor first",
    ),
    (
        FirstRunChoice::Skip,
        "[s]",
        "Skip for now (keep built-in defaults: 300/600L, 25KB/60KB)",
    ),
];

/// Props for [`FirstRunModal`].
#[derive(Clone, Debug)]
pub struct FirstRunModalProps {
    /// Project `.nyscope.toml` target display path.
    pub project_path: SharedStr,
    /// Global `config.toml` target display path.
    pub global_path: SharedStr,
    /// Invoked when the user chooses an option or presses `Esc`.
    pub on_select: Callback<FirstRunChoice>,
}

impl Props for FirstRunModalProps {
    fn props_eq(&self, other: &Self) -> bool {
        self.project_path == other.project_path && self.global_path == other.global_path
    }
}

/// Interactive first-run setup modal displayed when neither global nor project TOML exists.
pub struct FirstRunModal {
    selected: usize,
    on_select: Callback<FirstRunChoice>,
}

impl Component for FirstRunModal {
    type Props = FirstRunModalProps;
    type Message = ();

    fn create(props: &Self::Props, _ctx: &mut ComponentContext<Self>) -> Self {
        Self {
            selected: 0,
            on_select: props.on_select.clone(),
        }
    }

    fn update_props(
        &mut self,
        props: &Self::Props,
        _ctx: &mut ComponentContext<Self>,
    ) -> ShouldRender {
        self.on_select = props.on_select.clone();
        ShouldRender::No
    }

    fn on_event(
        &mut self,
        event: &UiEvent,
        _phase: EventPhase,
        ctx: &mut ComponentContext<Self>,
    ) -> EventPropagation {
        if let UiEvent::Key(k) = event
            && !matches!(k.kind, nyrui::core::events::KeyEventKind::Release)
        {
            match k.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    self.selected = self.selected.saturating_sub(1);
                    ctx.invalidate();
                    return EventPropagation::Stop;
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if self.selected + 1 < CHOICES.len() {
                        self.selected += 1;
                    }
                    ctx.invalidate();
                    return EventPropagation::Stop;
                }
                KeyCode::Enter => {
                    if let Some((choice, _, _)) = CHOICES.get(self.selected) {
                        self.on_select.emit(*choice);
                    }
                    return EventPropagation::Stop;
                }
                KeyCode::Char('p' | 'P') => {
                    self.on_select.emit(FirstRunChoice::Project);
                    return EventPropagation::Stop;
                }
                KeyCode::Char('g' | 'G') => {
                    self.on_select.emit(FirstRunChoice::Global);
                    return EventPropagation::Stop;
                }
                KeyCode::Char('b' | 'B') => {
                    self.on_select.emit(FirstRunChoice::Both);
                    return EventPropagation::Stop;
                }
                KeyCode::Char('c' | 'C') => {
                    self.on_select.emit(FirstRunChoice::Customize);
                    return EventPropagation::Stop;
                }
                KeyCode::Esc | KeyCode::Char('s' | 'S' | 'n' | 'N') => {
                    self.on_select.emit(FirstRunChoice::Skip);
                    return EventPropagation::Stop;
                }
                _ => {}
            }
        }
        EventPropagation::Continue
    }

    fn render(&self, props: &Self::Props, ctx: &RenderContext<Self>) -> UiNode {
        let theme = ctx.theme();
        let mut list = Column::new()
            .child_with(
                Constraint::Length(1),
                TextNode::new("No NyScope `.toml` configuration found yet. Set up config files?")
                    .style(
                        Style::default()
                            .fg(theme.palette.fg_primary)
                            .add_modifier(Modifier::BOLD),
                    ),
            )
            .child_with(
                Constraint::Length(1),
                TextNode::new(format!("  Project: {}", props.project_path))
                    .style(Style::default().fg(theme.palette.fg_muted)),
            )
            .child_with(
                Constraint::Length(1),
                TextNode::new(format!("  Global:  {}", props.global_path))
                    .style(Style::default().fg(theme.palette.fg_muted)),
            )
            .child(Spacer::length(1));

        for (idx, (_, key_hint, label)) in CHOICES.iter().enumerate() {
            let active = idx == self.selected;
            let marker = if active { "▸ " } else { "  " };
            let row_style = if active {
                Style::default()
                    .fg(theme.palette.fg_primary)
                    .bg(theme.palette.selection)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.palette.fg_primary)
            };
            let key_style = if active {
                Style::default()
                    .fg(theme.palette.accent)
                    .bg(theme.palette.selection)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(theme.palette.accent)
                    .add_modifier(Modifier::BOLD)
            };
            let line = Row::new()
                .child_with(
                    Constraint::Length(7),
                    TextNode::new(format!("{marker}{key_hint} ")).style(key_style),
                )
                .child_with(Constraint::Min(1), TextNode::new(*label).style(row_style));
            list = list.child_with(Constraint::Length(1), line);
        }

        list = list.child(Spacer::length(1)).child_with(
            Constraint::Length(1),
            TextNode::new(" ↑/↓ select · Enter confirm · p/g/b/c shortcut · Esc skip")
                .style(Style::default().fg(theme.palette.info)),
        );

        Panel::new()
            .title_centered("✦ Welcome to NyScope — Initial Setup")
            .variant(PanelVariant::Focused)
            .padding(Padding::symmetric(1, 2))
            .child(list)
            .into_node()
    }
}
