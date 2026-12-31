//! TUI typed routing, theme presets, scoped keymaps, and shared driver status for **NyScope**.

pub use crate::tui::config_form::ConfigEditorFields;
pub use crate::tui::filter::matches_live_filter;

use crate::config::NyScopeConfig;
use nyrui::prelude::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

/// Top-level workspace views navigated via `1`-`4` or `Tab`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
pub enum NyScopeRoute {
    /// Main findings table + bottom File Inspector.
    #[default]
    Files,
    /// Expandable directory hotspot tree.
    Hotspots,
    /// Language breakdown & aggregate metrics.
    Languages,
    /// Layered `.nyscope.toml` threshold & filter editor.
    Config,
}

impl NyScopeRoute {
    /// Zero-based tab index matching the header [`Tabs`] strip.
    #[must_use]
    pub const fn tab_index(self) -> usize {
        match self {
            Self::Files => 0,
            Self::Hotspots => 1,
            Self::Languages => 2,
            Self::Config => 3,
        }
    }

    /// Converts a zero-based tab index back into a [`NyScopeRoute`].
    #[must_use]
    pub const fn from_tab_index(index: usize) -> Self {
        match index {
            0 => Self::Files,
            1 => Self::Hotspots,
            2 => Self::Languages,
            _ => Self::Config,
        }
    }

    /// Cycles to the next route (`Tab`).
    #[must_use]
    pub const fn next(self) -> Self {
        Self::from_tab_index((self.tab_index() + 1) % 4)
    }

    /// Static scope key used in [`KeyScope::View`].
    #[must_use]
    pub const fn view_scope(self) -> &'static str {
        match self {
            Self::Files => "files",
            Self::Hotspots => "hotspots",
            Self::Languages => "languages",
            Self::Config => "config",
        }
    }

    /// Human-readable view title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Files => "Files",
            Self::Hotspots => "Hotspots",
            Self::Languages => "Languages",
            Self::Config => "Config",
        }
    }
}

impl Routable for NyScopeRoute {
    fn render(&self) -> UiNode {
        UiNode::text(self.title())
    }

    fn view_name(&self) -> Option<&'static str> {
        Some(self.view_scope())
    }
}

/// Active theme preset toggled at runtime with `Ctrl+T`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum ThemeMode {
    /// Signature Nyverune obsidian theme (`#100D16`, `#A855F7`, `#FF5CB8`).
    #[default]
    Nyverune,
    /// Built-in high-contrast light theme.
    Light,
}

impl ThemeMode {
    /// Resolves initial [`ThemeMode`] from `[appearance].theme`.
    #[must_use]
    pub fn from_config(cfg: &NyScopeConfig) -> Self {
        if cfg.appearance.is_light() {
            Self::Light
        } else {
            Self::Nyverune
        }
    }

    /// Toggles between [`ThemeMode::Nyverune`] and [`ThemeMode::Light`].
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Nyverune => Self::Light,
            Self::Light => Self::Nyverune,
        }
    }

    /// Resolves into a reactive [`Theme`].
    #[must_use]
    pub fn to_theme(self, cfg: &NyScopeConfig) -> Theme {
        match self {
            Self::Nyverune => cfg.theme.to_nyrui_theme(),
            Self::Light => Theme::light(),
        }
    }

    /// Short display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Nyverune => "Nyverune",
            Self::Light => "Light",
        }
    }

    /// Value persisted under `[appearance].theme`.
    #[must_use]
    pub const fn config_value(self) -> &'static str {
        match self {
            Self::Nyverune => "nyverune",
            Self::Light => "light",
        }
    }
}

/// Scoped keyboard shortcuts resolved via [`Keymap<NyScopeShortcut>`].
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum NyScopeShortcut {
    /// Jump to Files view (`1`).
    TabFiles,
    /// Jump to Hotspots view (`2`).
    TabHotspots,
    /// Jump to Languages view (`3`).
    TabLanguages,
    /// Jump to Config editor (`4`).
    TabConfig,
    /// Cycle to next tab (`Tab` when not in Config form).
    NextTab,
    /// Open fuzzy [`CommandPalette`] (`Ctrl+P`).
    OpenPalette,
    /// Focus live filter input on Files view (`/`).
    StartFilter,
    /// Clear active filter, return to Files, or open quit modal (`Esc`).
    ClearOrQuit,
    /// Cycle active sort column (`s`).
    CycleSort,
    /// Flip sort direction (`S`).
    ReverseSort,
    /// Toggle only-exceeded filter (`o`).
    ToggleOnlyExceeded,
    /// Copy selected file path (`c`).
    CopySelectedPath,
    /// Copy compact AI-ready digest (`y`).
    CopyAiDigest,
    /// Open selected file in `$VISUAL`/`$EDITOR` (`e`).
    OpenInEditor,
    /// Rescan project from disk (`r`).
    Rescan,
    /// Save `.nyscope.toml` in Config view (`Ctrl+S`).
    SaveConfig,
    /// Toggle Nyverune / Light theme (`Ctrl+T`).
    ToggleTheme,
    /// Open Help modal (`?`).
    OpenHelp,
    /// Open quit confirmation modal (`q`).
    RequestQuit,
    /// Force quit immediately (`Ctrl+Q`).
    ForceQuit,
}

/// Constructs NyScope's scoped [`Keymap<NyScopeShortcut>`].
#[must_use]
pub fn build_keymap() -> Keymap<NyScopeShortcut> {
    Keymap::new()
        .bind_in(KeyScope::Global, "1", NyScopeShortcut::TabFiles)
        .bind_in(KeyScope::Global, "2", NyScopeShortcut::TabHotspots)
        .bind_in(KeyScope::Global, "3", NyScopeShortcut::TabLanguages)
        .bind_in(KeyScope::Global, "4", NyScopeShortcut::TabConfig)
        .bind_in(KeyScope::Global, "ctrl+p", NyScopeShortcut::OpenPalette)
        .bind_in(KeyScope::Global, "ctrl+t", NyScopeShortcut::ToggleTheme)
        .bind_in(KeyScope::Global, "ctrl+s", NyScopeShortcut::SaveConfig)
        .bind_in(KeyScope::Global, "ctrl+q", NyScopeShortcut::ForceQuit)
        .bind_in(KeyScope::Global, "r", NyScopeShortcut::Rescan)
        .bind_in(KeyScope::Global, "y", NyScopeShortcut::CopyAiDigest)
        .bind_in(KeyScope::Global, "?", NyScopeShortcut::OpenHelp)
        .bind_in(KeyScope::Global, "q", NyScopeShortcut::RequestQuit)
        .bind_in(KeyScope::Global, "esc", NyScopeShortcut::ClearOrQuit)
        .bind_in(KeyScope::View("files"), "tab", NyScopeShortcut::NextTab)
        .bind_in(KeyScope::View("files"), "/", NyScopeShortcut::StartFilter)
        .bind_in(KeyScope::View("files"), "s", NyScopeShortcut::CycleSort)
        .bind_in(
            KeyScope::View("files"),
            "shift+s",
            NyScopeShortcut::ReverseSort,
        )
        .bind_in(
            KeyScope::View("files"),
            "o",
            NyScopeShortcut::ToggleOnlyExceeded,
        )
        .bind_in(
            KeyScope::View("files"),
            "c",
            NyScopeShortcut::CopySelectedPath,
        )
        .bind_in(KeyScope::View("files"), "e", NyScopeShortcut::OpenInEditor)
        .bind_in(KeyScope::View("hotspots"), "tab", NyScopeShortcut::NextTab)
        .bind_in(KeyScope::View("languages"), "tab", NyScopeShortcut::NextTab)
}

/// Shared synchronization handle between [`crate::tui::NyScopeApp`] and [`crate::tui::NyScopeTuiDriver`].
#[derive(Clone, Debug, Default)]
pub struct SharedTuiStatus {
    route: Rc<Cell<NyScopeRoute>>,
    quit: Rc<Cell<bool>>,
    filter_open: Rc<Cell<bool>>,
    pending_editor_file: Rc<RefCell<Option<PathBuf>>>,
}

impl SharedTuiStatus {
    /// Creates a new [`SharedTuiStatus`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the currently active route.
    #[must_use]
    pub fn route(&self) -> NyScopeRoute {
        self.route.get()
    }

    /// Updates the active route.
    pub fn set_route(&self, route: NyScopeRoute) {
        self.route.set(route);
    }

    /// Returns `true` when the user confirmed exit or pressed `Ctrl+Q`.
    #[must_use]
    pub fn should_quit(&self) -> bool {
        self.quit.get()
    }

    /// Marks the TUI loop to terminate.
    pub fn request_quit(&self) {
        self.quit.set(true);
    }

    /// Returns `true` while the live `/` filter bar is visible.
    #[must_use]
    pub fn filter_open(&self) -> bool {
        self.filter_open.get()
    }

    /// Sets whether the live `/` filter bar is visible.
    pub fn set_filter_open(&self, open: bool) {
        self.filter_open.set(open);
    }

    /// Queues a file path to open in `$VISUAL`/`$EDITOR` by suspending the alternate screen.
    pub fn queue_open_editor(&self, path: PathBuf) {
        *self.pending_editor_file.borrow_mut() = Some(path);
    }

    /// Takes a queued editor launch target, if any.
    pub fn take_pending_editor(&self) -> Option<PathBuf> {
        self.pending_editor_file.borrow_mut().take()
    }
}
