//! Interactive Nyverune TUI for **NyScope** built on [`nyrui`].
//!
//! Features:
//! - Four tabbed workspace views (`1 Files`, `2 Hotspots`, `3 Languages`, `4 Config`)
//! - Live `/` filter bar (`substring`, `.ext`, `lang:<id>`, `>N`, `sev:crit|warn`)
//! - Bottom **File Inspector** with structural top-level section outline
//! - `y` copies an ultra-compact AI-ready digest; `c` / `Ctrl+C` copies selected path
//! - Native `Ctrl+C`/`Ctrl+X`/`Ctrl+V` clipboard support inside all inputs via `nyrui::prelude::Clipboard`
//! - `Enter` / `e` opens the selected file in `$VISUAL`/`$EDITOR` cleanly suspending the alternate screen
//! - `Ctrl+P` fuzzy [`nyrui::prelude::CommandPalette`], `Ctrl+T` Nyverune/Light theme persistence, `?` Help, `q`/`Esc` Quit

pub mod app;
pub mod clipboard;
pub mod component;
pub mod config_form;
pub mod driver;
pub mod filter;
pub mod first_run;
pub mod modals;
pub mod overlays;
pub mod runner;
pub mod state;
pub mod views;

pub use app::{NyScopeApp, NyScopeAppProps, NyScopeMsg};
pub use driver::NyScopeTuiDriver;
pub use first_run::FirstRunChoice;
pub use runner::run_interactive_tui;
