#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { resolveBinary } from "../src/resolve.mjs";

let binPath;
try {
  binPath = resolveBinary();
} catch (err) {
  console.error(`[nyscope] ${err instanceof Error ? err.message : String(err)}`);
  process.exit(1);
}

const result = spawnSync(binPath, process.argv.slice(2), {
  stdio: "inherit",
  windowsHide: false,
});

if (result.error) {
  console.error(`[nyscope] Failed to launch '${binPath}': ${result.error.message}`);
  process.exit(1);
}

if (result.signal) {
  process.kill(process.pid, result.signal);
}

process.exit(result.status ?? 1);
