//! Interactive alternate-screen terminal runner and external `$VISUAL`/`$EDITOR` handoff.

use crate::config::NyScopeConfig;
use crate::tui::app::NyScopeMsg;
use crate::tui::driver::NyScopeTuiDriver;
use nyrui::crossterm::event;
use nyrui::prelude::*;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Duration;

/// Runs the interactive alternate-screen TUI event loop for **NyScope**.
pub async fn run_interactive_tui(
    root_dir: PathBuf,
    loaded_config: LoadedConfig<NyScopeConfig>,
    launch: TuiLaunchContext,
) -> Result<ExitCode, AppError> {
    let mut guard = TerminalGuard::enter()
        .map_err(|err| AppError::external(format!("failed to enter terminal raw mode: {err}")))?;

    let mut driver = NyScopeTuiDriver::new(root_dir, loaded_config, launch.context().clone());
    let mut needs_draw = true;

    loop {
        if driver.should_quit() {
            break;
        }

        if let Some(file_to_open) = driver.take_pending_editor() {
            let _ = guard.restore();
            let _ = open_in_external_editor(&file_to_open);
            guard = TerminalGuard::enter().map_err(|err| {
                AppError::external(format!("failed to restore terminal raw mode: {err}"))
            })?;
            driver.send_msg(NyScopeMsg::Rescan);
            needs_draw = true;
        }

        if driver.flush_if_dirty() {
            needs_draw = true;
        }
        if needs_draw {
            driver
                .render_terminal(guard.terminal_mut())
                .map_err(|err| AppError::external(format!("render failed: {err}")))?;
            needs_draw = false;
        }

        let has_event = event::poll(Duration::from_millis(25))
            .map_err(|err| AppError::external(format!("event poll failed: {err}")))?;
        if has_event {
            let raw = event::read()
                .map_err(|err| AppError::external(format!("event read failed: {err}")))?;
            if let Some(ui_event) = UiEvent::from_crossterm(raw) {
                driver.dispatch_event(&ui_event);
                needs_draw = true;
            }
        } else {
            tokio::task::yield_now().await;
        }
    }

    guard
        .restore()
        .map_err(|err| AppError::external(format!("failed to restore terminal: {err}")))?;
    Ok(ExitCode::SUCCESS)
}

fn open_in_external_editor(path: &Path) -> io::Result<()> {
    let editor = std::env::var("VISUAL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            std::env::var("EDITOR")
                .ok()
                .filter(|s| !s.trim().is_empty())
        })
        .unwrap_or_else(|| String::from("vi"));

    let mut parts = editor.split_whitespace();
    let Some(program) = parts.next() else {
        return Ok(());
    };
    let mut cmd = Command::new(program);
    for arg in parts {
        cmd.arg(arg);
    }
    cmd.arg(path);
    let _ = cmd.status()?;
    Ok(())
}
