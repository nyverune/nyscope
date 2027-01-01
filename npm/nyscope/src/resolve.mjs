import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";

const require = createRequire(import.meta.url);

export const PLATFORM_PACKAGES = Object.freeze({
  "linux:x64": { pkg: "@nyverune/nyscope-linux-x64", bin: "nyscope" },
  "linux:arm64": { pkg: "@nyverune/nyscope-linux-arm64", bin: "nyscope" },
  "darwin:arm64": { pkg: "@nyverune/nyscope-darwin-arm64", bin: "nyscope" },
  "darwin:x64": { pkg: "@nyverune/nyscope-darwin-x64", bin: "nyscope" },
  "win32:x64": { pkg: "@nyverune/nyscope-win32-x64", bin: "nyscope.exe" },
});

/**
 * Resolves the native `nyscope` executable path.
 * Resolution order:
 *   1. Explicit `options.bin` or `process.env.NYSCOPE_BIN`
 *   2. Installed platform optionalDependency (`@nyverune/nyscope-<os>-<arch>`)
 *   3. System `nyscope` binary on `PATH`
 */
export function resolveBinary(options = {}) {
  const override = options.bin || process.env.NYSCOPE_BIN;
  if (override && override.trim().length > 0) {
    return override.trim();
  }

  const key = `${process.platform}:${process.arch}`;
  const entry = PLATFORM_PACKAGES[key];
  if (entry) {
    try {
      const pkgJsonPath = require.resolve(`${entry.pkg}/package.json`);
      const candidate = join(dirname(pkgJsonPath), "bin", entry.bin);
      if (existsSync(candidate)) {
        return candidate;
      }
    } catch {
      // Optional platform package not installed; fall back to PATH lookup below.
    }
  }

  const fallbackName = process.platform === "win32" ? "nyscope.exe" : "nyscope";
  const pathEnv = process.env.PATH || "";
  const sep = process.platform === "win32" ? ";" : ":";
  for (const dir of pathEnv.split(sep)) {
    if (!dir) continue;
    const candidate = join(dir, fallbackName);
    if (existsSync(candidate)) {
      return candidate;
    }
  }

  const hint = entry
    ? `Expected optional package '${entry.pkg}' or a 'nyscope' binary in PATH.`
    : `Unsupported platform '${key}'. Install via 'cargo install nyscope' and ensure 'nyscope' is in PATH, or set NYSCOPE_BIN.`;
  throw new Error(`Could not locate native nyscope binary. ${hint}`);
}
