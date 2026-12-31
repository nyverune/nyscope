//! Deterministic TUI event driver & headless `TestBackend` renderer for **NyScope**.

use crate::config::NyScopeConfig;
use crate::tui::app::{NyScopeApp, NyScopeAppProps, NyScopeMsg};
use crate::tui::state::{NyScopeRoute, NyScopeShortcut, SharedTuiStatus, build_keymap};
use nyrui::prelude::*;
use nyrui::ratatui::Terminal;
use nyrui::ratatui::backend::{Backend, TestBackend};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

/// Interactive and deterministic headless TUI driver for **NyScope**.
pub struct NyScopeTuiDriver {
    runtime: Runtime,
    root: NodeId,
    status: SharedTuiStatus,
    keymap: Keymap<NyScopeShortcut>,
    renderer: RatatuiRenderer,
}

impl NyScopeTuiDriver {
    /// Mounts [`NyScopeApp`] inside a [`Runtime`] backed by `app_ctx`.
    #[must_use]
    pub fn new(
        root_dir: PathBuf,
        loaded_config: LoadedConfig<NyScopeConfig>,
        app_ctx: Arc<AppContext>,
    ) -> Self {
        let status = SharedTuiStatus::new();
        let mut runtime = Runtime::new().with_app_context(app_ctx);
        let desc = ComponentDescriptor::of::<NyScopeApp>(
            NyScopeAppProps {
                root: root_dir,
                loaded_config,
                status: status.clone(),
            },
            NodeKey::Explicit(Key::from("nyscope-root")),
        );
        let root = runtime.mount_root(desc);
        runtime.flush();

        let mut driver = Self {
            runtime,
            root,
            status,
            keymap: build_keymap(),
            renderer: RatatuiRenderer::new(),
        };
        driver.focus_primary_widget();
        driver
    }

    /// Returns the currently active [`NyScopeRoute`].
    #[must_use]
    pub fn current_route(&self) -> NyScopeRoute {
        self.status.route()
    }

    /// Returns `true` once the user confirmed quitting or pressed `Ctrl+Q`.
    #[must_use]
    pub fn should_quit(&self) -> bool {
        self.status.should_quit()
    }

    /// Takes a queued editor launch path (`Enter` / `e`).
    pub fn take_pending_editor(&self) -> Option<PathBuf> {
        self.status.take_pending_editor()
    }

    /// Flushes dirty reactive/component state if needed and reports whether a redraw is required.
    pub fn flush_if_dirty(&mut self) -> bool {
        if self.runtime.is_dirty() {
            self.runtime.flush();
            true
        } else {
            false
        }
    }

    /// Draws the current frame onto `terminal`.
    pub fn render_terminal<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()> {
        self.renderer
            .render_frame(terminal, &mut self.runtime, self.root)
            .map(|_| ())
    }

    /// Sends a [`NyScopeMsg`] directly and flushes reconciliation.
    pub fn send_msg(&mut self, msg: NyScopeMsg) {
        self.runtime.send_message(self.root, msg);
        self.runtime.flush();
        self.ensure_focus();
    }

    fn ensure_focus(&mut self) {
        if self.runtime.overlays.is_empty() && self.runtime.active_focus().is_none() {
            let _ = self.runtime.focus_next();
            self.runtime.flush();
        }
    }

    fn focus_primary_widget(&mut self) {
        if !self.runtime.overlays.is_empty() {
            return;
        }
        let _ = self.runtime.blur_focus();
        // Focusable #1 is the header `Tabs`; focusable #2 is the active view's primary widget
        // (`DataTable`, `TreeView`, or the first `TextInput` in `Config`).
        let _ = self.runtime.focus_next();
        let _ = self.runtime.focus_next();
        self.runtime.flush();
    }

    fn focus_text_input(&mut self) {
        for _ in 0..8 {
            if nyrui::core::events::is_editing_text(
                &self.runtime.arena,
                self.runtime.active_focus(),
            ) {
                break;
            }
            let _ = self.runtime.focus_next();
            self.runtime.flush();
        }
    }

    /// Dispatches a single [`UiEvent`] through overlays, scoped [`Keymap`], or widget tree.
    pub fn dispatch_event(&mut self, event: &UiEvent) {
        if let UiEvent::Key(key_ev) = event
            && matches!(key_ev.kind, nyrui::core::events::KeyEventKind::Release)
        {
            return;
        }

        if !self.runtime.overlays.is_empty() {
            let _ = self.runtime.handle_event(self.root, event);
            self.runtime.flush();
            if self.runtime.overlays.is_empty() {
                self.focus_primary_widget();
            } else {
                self.ensure_focus();
            }
            return;
        }

        self.ensure_focus();

        if let UiEvent::Key(key_ev) = event {
            let editing = nyrui::core::events::is_editing_text(
                &self.runtime.arena,
                self.runtime.active_focus(),
            );
            let chord = KeyChord::from_key_event(key_ev);

            // Allow native clipboard chords (`Ctrl+C`/`Ctrl+X`/`Ctrl+V`) to flow directly into
            // `TextInput` when editing text, while `Ctrl+C` outside inputs copies selected path.
            if chord.is_clipboard_chord() {
                if editing {
                    let _ = self.runtime.handle_event(self.root, event);
                    self.runtime.flush();
                    return;
                }
                if matches!(key_ev.code, KeyCode::Char('c' | 'C'))
                    && self.current_route() == NyScopeRoute::Files
                {
                    self.send_msg(NyScopeMsg::CopySelectedPath);
                    return;
                }
            }

            let resolve_ctx = KeyResolveContext {
                active_view: Some(self.current_route().view_scope()),
                has_overlay: false,
                has_component: false,
                is_editing_text: editing,
            };

            if let Some(shortcut) = self.keymap.resolve(chord, resolve_ctx).copied() {
                let prev_route = self.current_route();
                let msg = shortcut_to_msg(shortcut);
                let is_start_filter = matches!(msg, NyScopeMsg::StartFilter);
                self.send_msg(msg);
                if is_start_filter {
                    self.focus_text_input();
                } else if self.current_route() != prev_route {
                    self.focus_primary_widget();
                }
                return;
            }
        }

        let _ = self.runtime.handle_event(self.root, event);
        self.runtime.flush();
        self.ensure_focus();
    }

    /// Convenience helper for sending a key press in headless tests.
    pub fn press(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        self.dispatch_event(&UiEvent::key(KeyEvent::new(code, modifiers)));
    }

    /// Convenience helper for typing a string of characters in headless tests.
    pub fn type_text(&mut self, text: &str) {
        for ch in text.chars() {
            self.press(KeyCode::Char(ch), KeyModifiers::NONE);
        }
    }

    /// Renders a frame to a headless [`TestBackend`] and returns the visible buffer lines.
    pub fn render_to_string(&mut self, width: u16, height: u16) -> io::Result<String> {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend)?;
        self.render_terminal(&mut terminal)?;
        let buf = terminal.backend().buffer();
        let mut lines = Vec::with_capacity(usize::from(height));
        for y in 0..height {
            let mut row = String::with_capacity(usize::from(width));
            for x in 0..width {
                if let Some(cell) = buf.cell((x, y)) {
                    row.push_str(cell.symbol());
                }
            }
            lines.push(row.trim_end().to_string());
        }
        Ok(lines.join("\n"))
    }
}

const fn shortcut_to_msg(shortcut: NyScopeShortcut) -> NyScopeMsg {
    match shortcut {
        NyScopeShortcut::TabFiles => NyScopeMsg::Navigate(NyScopeRoute::Files),
        NyScopeShortcut::TabHotspots => NyScopeMsg::Navigate(NyScopeRoute::Hotspots),
        NyScopeShortcut::TabLanguages => NyScopeMsg::Navigate(NyScopeRoute::Languages),
        NyScopeShortcut::TabConfig => NyScopeMsg::Navigate(NyScopeRoute::Config),
        NyScopeShortcut::NextTab => NyScopeMsg::NextTab,
        NyScopeShortcut::OpenPalette => NyScopeMsg::OpenPalette,
        NyScopeShortcut::StartFilter => NyScopeMsg::StartFilter,
        NyScopeShortcut::ClearOrQuit => NyScopeMsg::ClearOrQuit,
        NyScopeShortcut::CycleSort => NyScopeMsg::CycleSort,
        NyScopeShortcut::ReverseSort => NyScopeMsg::ReverseSort,
        NyScopeShortcut::ToggleOnlyExceeded => NyScopeMsg::ToggleOnlyExceeded,
        NyScopeShortcut::CopySelectedPath => NyScopeMsg::CopySelectedPath,
        NyScopeShortcut::CopyAiDigest => NyScopeMsg::CopyAiDigest,
        NyScopeShortcut::OpenInEditor => NyScopeMsg::OpenSelectedInEditor,
        NyScopeShortcut::Rescan => NyScopeMsg::Rescan,
        NyScopeShortcut::SaveConfig => NyScopeMsg::SaveConfig,
        NyScopeShortcut::ToggleTheme => NyScopeMsg::ToggleTheme,
        NyScopeShortcut::OpenHelp => NyScopeMsg::OpenHelp,
        NyScopeShortcut::RequestQuit => NyScopeMsg::OpenQuitModal,
        NyScopeShortcut::ForceQuit => NyScopeMsg::Quit,
    }
}
