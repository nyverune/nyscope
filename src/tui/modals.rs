//! Focus-trapping modal dialogs (`?` Help guide and `q`/`Esc` Quit confirmation) for **NyScope**.

use nyrui::prelude::*;
use nyrui::ratatui::layout::Flex;
use nyrui::ratatui::style::{Modifier, Style};

/// Props for [`HelpModal`].
#[derive(Clone, Debug)]
pub struct HelpModalProps {
    /// Invoked when the user closes the help modal (`Esc`, `?`, or button).
    pub on_close: Callback<()>,
}

impl Props for HelpModalProps {
    fn props_eq(&self, _other: &Self) -> bool {
        true
    }
}

/// Interactive keyboard shortcut guide modal (`?`).
pub struct HelpModal {
    on_close: Callback<()>,
}

impl Component for HelpModal {
    type Props = HelpModalProps;
    type Message = ();

    fn create(props: &Self::Props, _ctx: &mut ComponentContext<Self>) -> Self {
        Self {
            on_close: props.on_close.clone(),
        }
    }

    fn update_props(
        &mut self,
        props: &Self::Props,
        _ctx: &mut ComponentContext<Self>,
    ) -> ShouldRender {
        self.on_close = props.on_close.clone();
        ShouldRender::No
    }

    fn on_event(
        &mut self,
        event: &UiEvent,
        _phase: EventPhase,
        _ctx: &mut ComponentContext<Self>,
    ) -> EventPropagation {
        if let UiEvent::Key(k) = event
            && !matches!(k.kind, nyrui::core::events::KeyEventKind::Release)
            && matches!(
                k.code,
                KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?' | 'q')
            )
        {
            self.on_close.emit(());
            return EventPropagation::Stop;
        }
        EventPropagation::Continue
    }

    fn render(&self, _props: &Self::Props, ctx: &RenderContext<Self>) -> UiNode {
        let theme = ctx.theme();
        let row = |keys: &'static str, desc: &'static str| {
            Row::new()
                .child_with(
                    Constraint::Length(14),
                    TextNode::new(format!(" {keys}")).style(
                        Style::default()
                            .fg(theme.palette.accent)
                            .add_modifier(Modifier::BOLD),
                    ),
                )
                .child_with(
                    Constraint::Min(1),
                    TextNode::new(desc).style(Style::default().fg(theme.palette.fg_primary)),
                )
        };

        Panel::new()
            .title_centered("NyScope Quick Guide & Shortcuts")
            .variant(PanelVariant::Focused)
            .padding(Padding::symmetric(1, 2))
            .child(
                Column::new()
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[1-4] / [Tab]",
                            "Switch views: Files, Hotspots, Languages, Config",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[↑/↓] [j/k]",
                            "Navigate rows and inspect file structural outline",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[/]",
                            "Live filter: substring, .ext, lang:rust, >400, sev:crit",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[s] / [S]",
                            "Cycle sort column (Lines/Code/Bytes/Ratio/Path) / reverse",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[o] / [r]",
                            "Toggle only-exceeded files / rescan project from disk",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row("[Enter] / [e]", "Open selected file in $VISUAL / $EDITOR"),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[c] / [y]",
                            "Copy selected file path / copy compact AI agent digest",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[Ctrl+C/V]",
                            "Native clipboard copy/paste inside filter & config inputs",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[Ctrl+S]",
                            "Save .nyscope.toml & rescan when editing Config",
                        ),
                    )
                    .child_with(
                        Constraint::Length(1),
                        row(
                            "[Ctrl+P/T]",
                            "Open Command Palette / toggle & save Nyverune/Light theme",
                        ),
                    )
                    .child(Spacer::length(1))
                    .child_with(
                        Constraint::Length(1),
                        TextNode::new(" Guiding principle: File size is a signal, not a verdict.")
                            .style(Style::default().fg(theme.palette.info)),
                    )
                    .child(Spacer::length(1))
                    .child_with(
                        Constraint::Length(1),
                        Row::new().flex(Flex::Center).child(
                            TextNode::new("  [Esc / Enter / ?] Close  ").style(
                                Style::default()
                                    .fg(theme.palette.bg_primary)
                                    .bg(theme.palette.accent)
                                    .add_modifier(Modifier::BOLD),
                            ),
                        ),
                    ),
            )
            .into_node()
    }
}

/// Props for [`QuitConfirmModal`].
#[derive(Clone, Debug)]
pub struct QuitConfirmModalProps {
    /// Invoked when the user confirms quitting (`Enter` / `y` / `q`).
    pub on_confirm: Callback<()>,
    /// Invoked when the user cancels quitting (`Esc` / `n`).
    pub on_cancel: Callback<()>,
}

impl Props for QuitConfirmModalProps {
    fn props_eq(&self, _other: &Self) -> bool {
        true
    }
}

/// Safe exit confirmation modal (`q` or `Esc`).
pub struct QuitConfirmModal {
    on_confirm: Callback<()>,
    on_cancel: Callback<()>,
}

impl Component for QuitConfirmModal {
    type Props = QuitConfirmModalProps;
    type Message = ();

    fn create(props: &Self::Props, _ctx: &mut ComponentContext<Self>) -> Self {
        Self {
            on_confirm: props.on_confirm.clone(),
            on_cancel: props.on_cancel.clone(),
        }
    }

    fn update_props(
        &mut self,
        props: &Self::Props,
        _ctx: &mut ComponentContext<Self>,
    ) -> ShouldRender {
        self.on_confirm = props.on_confirm.clone();
        self.on_cancel = props.on_cancel.clone();
        ShouldRender::No
    }

    fn on_event(
        &mut self,
        event: &UiEvent,
        _phase: EventPhase,
        _ctx: &mut ComponentContext<Self>,
    ) -> EventPropagation {
        if let UiEvent::Key(k) = event
            && !matches!(k.kind, nyrui::core::events::KeyEventKind::Release)
        {
            match k.code {
                KeyCode::Enter | KeyCode::Char('y' | 'Y' | 'q' | 'Q') => {
                    self.on_confirm.emit(());
                    return EventPropagation::Stop;
                }
                KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                    self.on_cancel.emit(());
                    return EventPropagation::Stop;
                }
                _ => {}
            }
        }
        EventPropagation::Continue
    }

    fn render(&self, _props: &Self::Props, ctx: &RenderContext<Self>) -> UiNode {
        let theme = ctx.theme();
        Panel::new()
            .title_centered("Exit NyScope?")
            .variant(PanelVariant::Focused)
            .padding(Padding::symmetric(1, 2))
            .child(
                Column::new()
                    .child_with(
                        Constraint::Length(1),
                        TextNode::new("Leave the interactive NyScope workspace?")
                            .style(Style::default().fg(theme.palette.fg_primary)),
                    )
                    .child(Spacer::length(1))
                    .child_with(
                        Constraint::Length(1),
                        Row::new()
                            .flex(Flex::Center)
                            .spacing(2)
                            .child(
                                TextNode::new(" [Enter / y] Quit ").style(
                                    Style::default()
                                        .fg(theme.palette.bg_primary)
                                        .bg(theme.palette.danger)
                                        .add_modifier(Modifier::BOLD),
                                ),
                            )
                            .child(
                                TextNode::new(" [Esc / n] Stay ").style(
                                    Style::default()
                                        .fg(theme.palette.fg_primary)
                                        .bg(theme.palette.bg_elevated),
                                ),
                            ),
                    ),
            )
            .into_node()
    }
}
