import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import * as esmApi from "../nyscope/src/index.mjs";

const require = createRequire(import.meta.url);
const cjsApi = require("../nyscope/src/index.cjs");

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const CLI_SHIM = join(REPO_ROOT, "npm/nyscope/bin/nyscope.mjs");
const STAGE_SCRIPT = join(REPO_ROOT, "npm/scripts/stage-packages.mjs");

test("resolveBinary locates nyscope via NYSCOPE_BIN or PATH", () => {
  const bin = esmApi.resolveBinary();
  assert.ok(bin.length > 0);
  assert.equal(cjsApi.resolveBinary(), bin);
});

test("CLI shim forwards flags and returns exit code 0 on clean repo", () => {
  const res = spawnSync(process.execPath, [CLI_SHIM, "check", "--format", "json"], {
    cwd: REPO_ROOT,
    encoding: "utf8",
  });
  assert.equal(res.status, 0, res.stderr);
  const parsed = JSON.parse(res.stdout);
  assert.equal(parsed.schema_version, 1);
  assert.equal(parsed.passed, true);
});

test("ESM and CJS APIs return typed schema_version=1 reports", async () => {
  const checkRes = await esmApi.check({ cwd: REPO_ROOT });
  assert.equal(checkRes.schema_version, 1);
  assert.equal(checkRes.passed, true);
  assert.ok(checkRes.summary.files_scanned > 0);

  const scanRes = await cjsApi.scan({ cwd: REPO_ROOT, limit: 3 });
  assert.equal(scanRes.schema_version, 1);
  assert.ok(scanRes.files.length <= 3);

  const inspectRes = await esmApi.inspect("src/main.rs", { cwd: REPO_ROOT });
  assert.equal(inspectRes.schema_version, 1);
  assert.equal(inspectRes.finding.language_id, "rust");
  assert.ok(Array.isArray(inspectRes.details.sections));

  const statsRes = await esmApi.stats({ cwd: REPO_ROOT });
  assert.equal(statsRes.schema_version, 1);
  assert.ok(statsRes.languages.some((l) => l.language_id === "rust"));

  const treeRes = await esmApi.tree({ cwd: REPO_ROOT, depth: 2 });
  assert.equal(treeRes.schema_version, 1);
  assert.ok(treeRes.directories.length > 0);

  const digest = await esmApi.aiDigest("inspect", "src/main.rs", { cwd: REPO_ROOT });
  assert.match(digest, /^NYSCOPE_INSPECT\s+/);
});

test("stage-packages.mjs stages platform + main packages with matching versions", () => {
  const tmp = mkdtempSync(join(tmpdir(), "nyscope-npm-test-"));
  try {
    const fakeBinDir = join(tmp, "bin-src");
    const distDir = join(tmp, "dist");
    const outDir = join(tmp, "stage");
    mkdirSync(fakeBinDir, { recursive: true });
    mkdirSync(distDir, { recursive: true });

    writeFileSync(join(fakeBinDir, "nyscope"), "#!/bin/sh\necho ok\n");
    const tarPath = join(distDir, "nyscope-v0.1.3-x86_64-unknown-linux-gnu.tar.gz");
    const tarRes = spawnSync("tar", ["-czf", tarPath, "-C", fakeBinDir, "nyscope"]);
    assert.equal(tarRes.status, 0);

    const stageRes = spawnSync(
      process.execPath,
      [STAGE_SCRIPT, "--version", "v0.1.3", "--dist", distDir, "--out", outDir],
      { encoding: "utf8" }
    );
    assert.equal(stageRes.status, 0, stageRes.stderr);

    const manifest = JSON.parse(readFileSync(join(outDir, "manifest.json"), "utf8"));
    assert.equal(manifest.version, "0.1.3");
    assert.deepEqual(manifest.packages, ["nyscope-linux-x64", "nyscope"]);

    const mainPkg = JSON.parse(readFileSync(join(outDir, "nyscope/package.json"), "utf8"));
    assert.equal(mainPkg.version, "0.1.3");
    assert.deepEqual(mainPkg.optionalDependencies, { "@nyverune/nyscope-linux-x64": "0.1.3" });
    assert.ok(existsSync(join(outDir, "nyscope-linux-x64/bin/nyscope")));
    assert.ok(existsSync(join(outDir, "nyscope/LICENSE")));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
