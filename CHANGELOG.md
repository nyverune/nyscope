# Changelog

All notable changes to **NyScope** will be documented in this file.

## [0.1.3] - 2026-12-31

### Added
- `[cli]` configuration section in `.nyscope.toml` and `~/.config/nyscope/config.toml` to automatically inject global and per-subcommand flags (`scan`, `check`, `top`, `tree`, `stats`, `inspect`) with explicit CLI precedence and `--no-default-flags` (`NYSCOPE_NO_DEFAULT_FLAGS`) bypass.
- Named `[profiles.<name>]` CLI flag presets activated via `--profile <NAME>` / `-P <NAME>` (or `NYSCOPE_PROFILE`), validated by `nyscope config --validate`.

## [0.1.2] - 2026-12-31

### Added
- `--staged` flag on `nyscope check` and `nyscope scan` to inspect only Git-staged files (`git diff --cached`), ideal for fast `pre-commit` Git hooks and Husky.
- Integrated `nyscope check --staged --strict` into `.githooks/pre-commit` and documented Git hook setup in `README.md`.

## [0.1.1] - 2026-12-31

### Added
- Interactive **First-Run Setup Modal** in the TUI when neither `~/.config/nyscope/config.toml` nor `.nyscope.toml` exists yet, allowing users to create project `.nyscope.toml` (`p`), global `config.toml` (`g`), both (`b`), jump to `4 Config` (`c`), or skip (`s`/`Esc`).
- `nyscope init --global` CLI flag to generate a starter `~/.config/nyscope/config.toml`.

## [0.1.0] - 2026-12-31

### Added
- Clean Rust (Edition 2024) implementation of **NyScope** on top of `nyrui = "0.3.1"`.
- Fast streaming file-size, line-count (`lines`, `code`, `comment`, `blank`), longest-line, indentation, and top-level structural outline analyzer across 45+ programming languages with NUL-byte binary skipping.
- Layered global (`~/.config/nyscope/config.toml`) + project-local (`.nyscope.toml` / `nyscope.toml`) + explicit (`--config` / `$NYSCOPE_CONFIG`) TOML configuration powered by `nyrui::prelude::ConfigLoader`.
- Per-path glob threshold overrides (`[[overrides]]`), `.gitignore` / `.nyscopeignore` respect, and Git-aware `--changed` / `--changed-ref` scoping.
- Dual-interface CLI subcommands: `scan`, `check` (CI gate with exit code `1` and intact `stdout`), `top`, `tree`, `stats`, `inspect`, `init`, and `config`, supporting `--format table|plain|json` (`schema_version = 1`) and token-efficient `--ai` digests.
- Interactive Nyverune TUI with `Files` + live structural `File Inspector`, expandable `Hotspots` `TreeView`, `Languages` breakdown, editable `Config` `.nyscope.toml` form, live `/` query filter, `y` AI digest copy, `Ctrl+P` Command Palette, `Ctrl+T` persistent theme toggle, and native `Ctrl+C`/`Ctrl+V`/`Ctrl+X` clipboard support.
- Automatic TTY degradation: bare `nyscope` launches TUI in a terminal and headless `scan` when piped.
