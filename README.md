# NyScope

**Lightweight, configurable source code analyzer** built in Rust with [`nyrui`](https://crates.io/crates/nyrui).

> *File size is a signal, not a verdict.* NyScope surfaces oversized files, directory hotspots, and top-level structural outlines early—designed to look sharp for developers in an interactive Nyverune TUI and stay fast, deterministic, and token-efficient for AI coding agents and CI pipelines.

---

## Features

- **Dual-Interface (TUI + CLI):** Run bare `nyscope` in a terminal to open the interactive Nyverune TUI (`1 Files`, `2 Hotspots`, `3 Languages`, `4 Config`). Pipe it (`nyscope | ...`) or call subcommands (`scan`, `check`, `top`, `tree`, `stats`, `inspect`, `init`, `config`) for instant headless output.
- **File Size & Line Metrics:** Streaming measurement of total lines, code/comment/blank lines, bytes, longest line, indentation depth, and top-level structural outline sections—with automatic NUL-byte binary skipping.
- **Layered TOML Configuration (Global + Project):** Powered by `nyrui::ConfigLoader`, automatically merging:
  1. Built-in defaults (`warn_lines = 300`, `max_lines = 600`, `warn_bytes = 25KB`, `max_bytes = 60KB`)
  2. Global user config (`~/.config/nyscope/config.toml`)
  3. Project-local config (`.nyscope.toml` or `nyscope.toml` in cwd or any ancestor)
  4. Explicit `--config <FILE>` or `$NYSCOPE_CONFIG`
  5. Per-command CLI flags
- **Per-Path Overrides (`[[overrides]]`):** Relax or tighten thresholds for tests, migrations, or generated modules using glob patterns.
- **Git-Aware Scoping (`--changed` / `--changed-ref`):** Analyze only files modified in your working tree or relative to `main`.
- **AI-Friendly `--ai` Digest & Stable JSON (`schema_version = 1`):** Ultra-compact token-efficient digests for LLM agents (`nyscope check --ai`, `nyscope inspect <file> --ai`, or press `y` in the TUI to copy the AI digest straight to your clipboard).
- **Predictable CI Gates:** `nyscope check` writes full output (`table`, `plain`, `json`, or `--ai`) to `stdout` and exits `0` when clean or `1` when thresholds are violated (`--strict` also fails on warnings).

---

## Quick Start

```bash
# Launch interactive Nyverune TUI (or auto-scan when piped)
nyscope

# Scan current project and list largest files
nyscope scan
nyscope top 10

# CI threshold gate (exit 0 clean, exit 1 on critical violations)
nyscope check
nyscope check --strict --format json
nyscope check --staged --strict       # ideal for pre-commit Git hooks
nyscope check --changed --ai

# Directory hotspots & language breakdown
nyscope tree --depth 3
nyscope stats

# Deep structural outline for a single file (great before refactoring)
nyscope inspect src/tui/mod.rs
nyscope inspect src/tui/mod.rs --ai

# Generate a starter .nyscope.toml and inspect active config layers
nyscope init
nyscope config --validate
```

---

## Layered Configuration Example (`.nyscope.toml`)

```toml
[thresholds]
warn_lines = 300
max_lines = 600
warn_bytes = "25KB"
max_bytes = "60KB"

[filters]
respect_gitignore = true
exclude = ["**/generated/**", "**/*.snap"]
extensions = []
languages = []

[output]
sort = "lines"
ascending = false
only_exceeded = false

[[overrides]]
glob = "**/tests/**"
warn_lines = 600
max_lines = 1200

# Automatic CLI flags per subcommand (great for repos without package.json/Makefile)
[cli]
global = []
scan = ["--only-exceeded"]
check = ["--strict"]

# Reusable named presets (`nyscope --profile ci check` or `nyscope -P ai scan`)
[profiles.ci]
global = ["--format", "json"]
check = ["--strict", "--changed-ref", "origin/main"]

[profiles.ai]
global = ["--ai"]
scan = ["--only-exceeded", "--limit", "15"]
```

Explicit CLI flags always override `[cli]` and `[profiles.<name>]`, and `--no-default-flags` (or `NYSCOPE_NO_DEFAULT_FLAGS=1`) bypasses automatic flags for one-off runs.

Global defaults can be placed in `~/.config/nyscope/config.toml` (including `[appearance] theme = "nyverune"` or `"light"`, custom `[theme]` TrueColor tokens, `[cli]`, and `[profiles.*]`).

---

## Interactive TUI Shortcuts

| Key | Action |
|---|---|
| `1`–`4` / `Tab` | Switch views (`Files`, `Hotspots`, `Languages`, `Config`) |
| `↑` / `↓` / `j` / `k` | Navigate files and update the live File Inspector |
| `/` | Live filter (`substring`, `.rs`, `lang:rust`, `>400`, `sev:crit`) |
| `s` / `S` | Cycle sort metric (`Lines`, `Code`, `Size`, `Ratio`, `Path`) / reverse |
| `o` / `r` | Toggle exceeded-only files / rescan from disk |
| `Enter` / `e` | Open selected file in `$VISUAL` / `$EDITOR` |
| `c` / `y` | Copy selected file path / copy compact AI digest |
| `Ctrl+C` / `Ctrl+V` / `Ctrl+X` | Native clipboard copy/paste/cut inside filter & config inputs |
| `Ctrl+S` | Save `.nyscope.toml` & rescan in Config view |
| `Ctrl+P` / `Ctrl+T` | Command Palette / toggle & save Nyverune/Light theme |
| `?` / `q` / `Ctrl+Q` | Help modal / Quit confirmation / Force quit |

---

## Git Hooks (`pre-commit` / Husky)

Drop `nyscope check --staged` into `.githooks/pre-commit` or `.husky/pre-commit` so only staged files are checked before every commit (exits `0` when clean, `1` when thresholds are exceeded):

```sh
#!/usr/bin/env sh
set -eu
nyscope check --staged --strict
```

---

## License

MIT © Nyverune
