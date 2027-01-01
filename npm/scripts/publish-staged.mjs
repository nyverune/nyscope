#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

function parseArgs(argv) {
  const opts = {
    dir: join(REPO_ROOT, "npm/stage"),
    tag: "latest",
    dryRun: false,
    provenance: Boolean(process.env.GITHUB_ACTIONS),
  };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--dir") opts.dir = resolve(argv[++i] || "");
    else if (arg === "--tag") opts.tag = argv[++i] || "latest";
    else if (arg === "--dry-run") opts.dryRun = true;
    else if (arg === "--provenance") opts.provenance = true;
    else if (arg === "--no-provenance") opts.provenance = false;
    else throw new Error(`Unknown argument: ${arg}`);
  }
  return opts;
}

function isAlreadyPublished(pkgName, version) {
  const res = spawnSync("npm", ["view", `${pkgName}@${version}`, "version"], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });
  return res.status === 0 && res.stdout.trim() === version;
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  const manifestPath = join(opts.dir, "manifest.json");
  if (!existsSync(manifestPath)) {
    throw new Error(`Missing manifest.json in '${opts.dir}'. Run stage-packages.mjs first.`);
  }

  const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
  for (const relDir of manifest.packages) {
    const pkgDir = join(opts.dir, relDir);
    const pkgJson = JSON.parse(readFileSync(join(pkgDir, "package.json"), "utf8"));
    const label = `${pkgJson.name}@${pkgJson.version}`;

    if (!opts.dryRun && isAlreadyPublished(pkgJson.name, pkgJson.version)) {
      console.log(`[publish] Skipping ${label} (already published on npm)`);
      continue;
    }

    const args = ["publish", "--access", "public", "--tag", opts.tag];
    if (opts.provenance) args.push("--provenance");
    if (opts.dryRun) args.push("--dry-run");

    console.log(`[publish] npm ${args.join(" ")}  (${label})`);
    const res = spawnSync("npm", args, { cwd: pkgDir, stdio: "inherit" });
    if (res.status !== 0) {
      throw new Error(`npm publish failed for ${label} (exit ${res.status})`);
    }
  }
}

main();
