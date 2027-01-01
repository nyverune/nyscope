# `@nyverune/nyscope`

**Prebuilt native Rust binaries and typed TypeScript / Node.js API for [NyScope](https://github.com/nyverune/nyscope)** — the lightweight, configurable source code size & hotspot analyzer.

- **Zero runtime dependencies & zero `postinstall` scripts** — installs the exact native binary for Linux (`x64`/`arm64`), macOS (`arm64`/`x64`), and Windows (`x64`) via npm `optionalDependencies`.
- **Full CLI + interactive Nyverune TUI** (`npx @nyverune/nyscope`).
- **Typed ESM + CJS API** matching NyScope's stable JSON schema (`schema_version = 1`).

---

## Install

```bash
# Run on demand
npx @nyverune/nyscope check

# Or add as a devDependency
pnpm add -D @nyverune/nyscope
npm install -D @nyverune/nyscope
```

### `package.json` & Husky Example

```json
{
  "scripts": {
    "scope": "nyscope",
    "scope:check": "nyscope check --strict",
    "scope:staged": "nyscope check --staged --strict"
  }
}
```

---

## TypeScript / Node.js API

```ts
import { check, inspect, scan, stats, tree, aiDigest } from "@nyverune/nyscope";

// CI threshold gate
const gate = await check({ strict: true, changed: true });
if (!gate.passed) {
  console.error("Exceeded files:", gate.violations.map((v) => v.path));
  process.exit(1);
}

// Structural outline of a single file
const detail = await inspect("src/index.ts");
console.log(detail.finding.lines, detail.details.sections);

// Ultra-compact LLM digest
const digest = await aiDigest("check", { changed: true });
console.log(digest);
```

---

## Supported Platforms

| Platform | Package |
| :--- | :--- |
| Linux `x64` (glibc) | `@nyverune/nyscope-linux-x64` |
| Linux `arm64` (glibc) | `@nyverune/nyscope-linux-arm64` |
| macOS `arm64` (Apple Silicon) | `@nyverune/nyscope-darwin-arm64` |
| macOS `x64` (Intel) | `@nyverune/nyscope-darwin-x64` |
| Windows `x64` | `@nyverune/nyscope-win32-x64` |

Override the resolved binary anytime via `NYSCOPE_BIN=/path/to/nyscope`.

---

## License

MIT © Nyverune. See [nyverune/nyscope](https://github.com/nyverune/nyscope) for full documentation.
