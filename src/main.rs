//! Binary entrypoint for **NyScope** (dual-interface Nyverune TUI + headless CLI/AI analyzer).

use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    nyscope::run_cli().await
}
