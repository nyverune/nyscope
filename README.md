<h1 align="center">NyScope</h1>

<p align="center">
  <strong>Lightweight, configurable source code analyzer with an interactive Nyverune TUI and AI/CI-friendly CLI</strong><br/>
  Built in Rust with <a href="https://crates.io/crates/nyrui"><code>nyrui</code></a>.
</p>

<p align="center">
  <a href="https://github.com/nyverune/nyscope/actions/workflows/ci.yml"><img src="https://github.com/nyverune/nyscope/actions/workflows/ci.yml/badge.svg" alt="CI Status" height="28" /></a>
  <a href="https://crates.io/crates/nyscope"><img src="https://img.shields.io/crates/v/nyscope?style=for-the-badge&color=A855F7&labelColor=181224" alt="crates.io" height="28" /></a>
  <a href="https://github.com/nyverune/nyrui"><img src="https://raw.githubusercontent.com/nyverune/nyrui/main/assets/badges/built-with-nyrui.svg" alt="Built with Nyrui" height="28" /></a>
  <a href="https://github.com/nyverune/brand"><img src="https://raw.githubusercontent.com/nyverune/brand/main/assets/badges/ecosystem-nyverune.svg" alt="Ecosystem: Nyverune" height="28" /></a>
  <a href="Cargo.toml"><img src="https://raw.githubusercontent.com/nyverune/nyrui/main/assets/badges/rust-1.85.svg" alt="Rust 1.85+ Edition 2024" height="28" /></a>
  <a href="Cargo.toml"><img src="https://raw.githubusercontent.com/nyverune/nyrui/main/assets/badges/unsafe-forbid.svg" alt="unsafe: forbid" height="28" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-A855F7?style=for-the-badge" alt="MIT License" height="28" /></a>
</p>

---

> *File size is a signal, not a verdict.* NyScope surfaces oversized files, directory hotspots, and top-level structural outlines early—designed to look sharp for developers in an interactive Nyverune TUI and stay fast, deterministic, and token-efficient for AI coding agents and CI pipelines.

---

## Highlights

- **Dual-Interface (TUI + CLI):** Run bare `nyscope` in a terminal to open the interactive Nyverune TUI (`1 Files`, `2 Hotspots`, `3 Languages`, `4 Config`). Pipe it (`nyscope | ...`) or call subcommands (`scan`, `check`, `top`, `tree`, `stats`, `inspect`, `init`, `config`) for instant headless output.
- **Streaming File Metrics & Structural Outlines:** Measures total lines, code/comment/blank lines, bytes, longest line, indentation depth, and top-level structural sections—with automatic NUL-byte binary skipping.
- **Layered TOML Configuration (Global + Project):** Powered by `nyrui::ConfigLoader`, automatically merging:
  1. Built-in defaults (`warn_lines = 300`, `max_lines = 600`, `warn_bytes = 25KB`, `max_bytes = 60KB`)
  2. Global user config (`~/.config/nyscope/config.toml`)
  3. Project-local config (`.nyscope.toml` or `nyscope.toml` in cwd or any ancestor)
  4. Explicit `--config <FILE>` or `$NYSCOPE_CONFIG`
  5. Per-command CLI flags
- **Code-Line Thresholds (`--metric code`):** Evaluate `warn_lines`/`max_lines` against total `lines` or non-blank, non-comment `code_lines` globally or per override.
- **Per-Path & Per-Language Overrides (`[[overrides]]`):** Relax or tighten thresholds by glob pattern and/or `languages = ["markdown", "terraform", "vue"]`—with automatic proportional `warn_bytes`/`max_bytes` scaling when raising line limits.
- **Git-Aware Scoping & Diff Deltas (`--changed` / `--staged` / `--changed-ref`):** Analyze only modified or staged files and see exact net line deltas (`+45L`) directly in tables, `--ai` digests, and JSON.
- **AI-Friendly `--ai` Digest & Stable JSON (`schema_version = 1`):** Ultra-compact token-efficient digests for LLM agents (`nyscope check --ai`, `nyscope inspect <file> --ai`, or press `y` in the TUI to copy the AI digest straight to your clipboard).
- **Predictable CI Gates:** `nyscope check` writes full output (`table`, `plain`, `json`, or `--ai`) to `stdout` and exits `0` when clean or `1` when thresholds are violated (`--strict` also fails on warnings).
- **First-Class Neovim Integration:** Deeply integrated into [**`nyverune/nyvim`**](https://github.com/nyverune/nyvim) with live Lualine line budgets, soft diagnostics on save, Telescope violation pickers, structural outline jumps, zero-nesting `$VISUAL` file opening, and direct `--ai` piping into Antigravity CLI (`agy`).

---

## Installation

### From npm (Node.js / TypeScript)

```bash
# Run on demand (prebuilt native binaries via optionalDependencies, zero postinstall scripts)
npx @nyverune/nyscope check

# Or add as a devDependency
pnpm add -D @nyverune/nyscope
```

```ts
import { check, inspect, aiDigest } from "@nyverune/nyscope";

const gate = await check({ strict: true, changed: true });
const file = await inspect("src/index.ts");
const digest = await aiDigest("check", { changed: true });
```

### GitHub Actions (Official Action)

Run NyScope in CI without installing Rust or Cargo:

```yaml
- uses: nyverune/nyscope@v0.2.0
  with:
    strict: true
    metric: code
    changed-ref: origin/main
```

### From crates.io

```bash
cargo install nyscope
```

### Prebuilt Binaries

Install the precompiled binary with [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall):

```bash
cargo binstall nyscope
```

Or download an archive directly from [GitHub Releases](https://github.com/nyverune/nyscope/releases) (`x86_64`/`aarch64` Linux, Intel/Apple Silicon macOS, and `x86_64` Windows) and verify its SHA-256 checksum against `checksums.txt`.

### From Source

Requires Rust **1.85+** (Edition 2024):

```bash
git clone https://github.com/nyverune/nyscope.git
cd nyscope
cargo install --path .
```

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

## Layered Configuration (`.nyscope.toml`)

```toml
[thresholds]
threshold_metric = "lines" # or "code" (non-blank, non-comment code lines)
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

# Raising warn_lines/max_lines automatically scales warn_bytes/max_bytes proportionally
# unless set explicitly (use "0" to disable byte thresholds).
[[overrides]]
glob = "**/tests/**"
warn_lines = 600
max_lines = 1200

[[overrides]]
languages = ["markdown", "terraform", "vue"]
threshold_metric = "code"
warn_lines = 500
max_lines = 1000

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
| :--- | :--- |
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

## Development & Verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

---

## Nyverune Ecosystem

| Repository | Role |
| :--- | :--- |
| [**`nyverune/brand`**](https://github.com/nyverune/brand) | Official visual identity, 14 TrueColor/ANSI tokens & UI guidelines |
| [**`nyverune/nyrui`**](https://github.com/nyverune/nyrui) | Declarative Rust TUI & dual-interface CLI framework |
| [**`nyverune/nysh`**](https://github.com/nyverune/nysh) | SSH identity & Git repository manager built with Nyrui |
| [**`nyverune/nyvim`**](https://github.com/nyverune/nyvim) | AI-native Neovim distribution integrating `agy`, `nyscope`, `nysh`, and LazyGit |
| [**`nyverune/dotfiles`**](https://github.com/nyverune/dotfiles) | Arch Linux + Hyprland + Quickshell Wayland desktop environment |
| [**`nyverune/nyverune-corne`**](https://github.com/nyverune/nyverune-corne) | Custom 42-key Corne (crkbd) QMK firmware, combos, OLED & SVG diagrams |

---

## License

MIT © Nyverune. See [`LICENSE`](LICENSE) for details.
