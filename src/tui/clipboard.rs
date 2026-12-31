//! System clipboard provider backed by `arboard` (with Wayland `wayland-data-control`)
//! and graceful fallback to [`nyrui::prelude::OsClipboard`].

use nyrui::prelude::{Clipboard, ClipboardProvider, OsClipboard};

/// Cross-platform clipboard provider combining `arboard` with [`OsClipboard`] fallback.
#[derive(Copy, Clone, Debug, Default)]
pub struct ArboardClipboard;

impl ClipboardProvider for ArboardClipboard {
    fn get_text(&self) -> Result<String, String> {
        if let Ok(mut cb) = arboard::Clipboard::new()
            && let Ok(text) = cb.get_text()
        {
            return Ok(text);
        }
        OsClipboard.get_text()
    }

    fn set_text(&self, text: &str) -> Result<(), String> {
        if let Ok(mut cb) = arboard::Clipboard::new()
            && cb.set_text(text.to_string()).is_ok()
        {
            return Ok(());
        }
        OsClipboard.set_text(text)
    }
}

/// Constructs the default production [`Clipboard`] service for NyScope.
#[must_use]
pub fn default_clipboard() -> Clipboard {
    Clipboard::new(ArboardClipboard)
}
