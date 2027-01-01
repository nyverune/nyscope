# Changelog

All notable changes to **NyScope** will be documented in this file.

## [0.2.1] - 2027-01-01

### Improved
- **Active `threshold_metric` visibility in CLI reports:** `nyscope config --validate` now displays `metric = <lines|code>` in table output (and `threshold_metric` in plain output), and `nyscope scan` / `nyscope check` summary lines explicitly include `(lines)` or `(code)` next to line limits (e.g. `limits: 300/600L (code), 25KB/60KB`).
- **Cleaner passing `nyscope check` output:** Omitted the redundant `✓ No matching files found.` notice before `✓ All N scanned files are within thresholds.` when a check passes with zero violations.

## [0.2.0] - 2026-12-31

### Added
- **Code-line threshold metric (`threshold_metric = "code"`):** Evaluate `warn_lines` and `max_lines` against non-blank, non-comment `code_lines` via `[thresholds]`, per-`[[overrides]]`, or `--metric code`, preventing penalties on well-documented Python, Vue SFC, and TypeScript files.
- **Language-aware `[[overrides]]` (`languages = [...]`) & expanded language detection:** Target overrides directly by language (e.g. `languages = ["markdown", "terraform", "vue"]`) with optional `glob`, plus dedicated detection for `.vue`, `.svelte`, `.astro`, `.tf`/`.tfvars` (Terraform), and `Dockerfile.*` variants.
- **Proportional byte-threshold scaling in `[[overrides]]`:** Raising `warn_lines`/`max_lines` in an override automatically scales `warn_bytes`/`max_bytes` proportionally unless byte limits are explicitly overridden (or set to `"0"` to disable byte checks).
- **Git diff line deltas (`--staged`, `--changed`, `--changed-ref`):** Computes net line deltas (`added - removed`) via `git diff --numstat`, displayed in a `DELTA` column (`+45L` / `-12L`), `--ai` digests (`diff=+45L`), and optional `delta_lines` JSON field.
- **Official GitHub Action (`action.yml`):** Drop-in composite action (`nyverune/nyscope@v0`) that downloads and SHA-256-verifies the prebuilt binary without requiring a Rust toolchain, posting results to `$GITHUB_STEP_SUMMARY`.
- **Official npm & TypeScript package (`@nyverune/nyscope`):** Prebuilt native binaries via platform `optionalDependencies` plus typed ESM/CJS programmatic API (`schema_version = 1`).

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
