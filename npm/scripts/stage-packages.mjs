#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const REPO_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

const TARGETS = [
  {
    triple: "x86_64-unknown-linux-gnu",
    archive: "tar.gz",
    dir: "nyscope-linux-x64",
    pkg: "@nyverune/nyscope-linux-x64",
    os: ["linux"],
    cpu: ["x64"],
    libc: ["glibc"],
    bin: "nyscope",
  },
  {
    triple: "aarch64-unknown-linux-gnu",
    archive: "tar.gz",
    dir: "nyscope-linux-arm64",
    pkg: "@nyverune/nyscope-linux-arm64",
    os: ["linux"],
    cpu: ["arm64"],
    libc: ["glibc"],
    bin: "nyscope",
  },
  {
    triple: "aarch64-apple-darwin",
    archive: "tar.gz",
    dir: "nyscope-darwin-arm64",
    pkg: "@nyverune/nyscope-darwin-arm64",
    os: ["darwin"],
    cpu: ["arm64"],
    bin: "nyscope",
  },
  {
    triple: "x86_64-apple-darwin",
    archive: "tar.gz",
    dir: "nyscope-darwin-x64",
    pkg: "@nyverune/nyscope-darwin-x64",
    os: ["darwin"],
    cpu: ["x64"],
    bin: "nyscope",
  },
  {
    triple: "x86_64-pc-windows-msvc",
    archive: "zip",
    dir: "nyscope-win32-x64",
    pkg: "@nyverune/nyscope-win32-x64",
    os: ["win32"],
    cpu: ["x64"],
    bin: "nyscope.exe",
  },
];

function parseArgs(argv) {
  const opts = { version: "", dist: "", out: join(REPO_ROOT, "npm/stage") };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--version") opts.version = (argv[++i] || "").replace(/^v/, "");
    else if (arg === "--dist") opts.dist = resolve(argv[++i] || "");
    else if (arg === "--out") opts.out = resolve(argv[++i] || "");
    else throw new Error(`Unknown argument: ${arg}`);
  }
  if (!opts.version) throw new Error("Missing required --version <X.Y.Z>");
  if (!opts.dist || !existsSync(opts.dist)) throw new Error(`Missing or invalid --dist directory: ${opts.dist}`);
  return opts;
}

function findArchive(distDir, target) {
  const files = readdirSync(distDir);
  const suffix = `${target.triple}.${target.archive}`;
  const match = files.find((f) => f.endsWith(suffix));
  return match ? join(distDir, match) : null;
}

function extractBinary(archivePath, archiveType, binName, tmpDir) {
  rmSync(tmpDir, { recursive: true, force: true });
  mkdirSync(tmpDir, { recursive: true });

  const cmd = archiveType === "tar.gz" ? "tar" : "unzip";
  const args = archiveType === "tar.gz" ? ["-xzf", archivePath, "-C", tmpDir] : ["-qo", archivePath, "-d", tmpDir];
  const res = spawnSync(cmd, args, { stdio: "inherit" });
  if (res.status !== 0) {
    throw new Error(`Failed to extract '${archivePath}' with '${cmd}' (exit ${res.status})`);
  }

  const direct = join(tmpDir, binName);
  if (existsSync(direct)) return direct;

  for (const entry of readdirSync(tmpDir, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      const nested = join(tmpDir, entry.name, binName);
      if (existsSync(nested)) return nested;
    }
  }
  throw new Error(`Binary '${binName}' not found inside archive '${archivePath}'`);
}

function main() {
  const { version, dist, out } = parseArgs(process.argv.slice(2));
  const licensePath = join(REPO_ROOT, "LICENSE");

  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });

  const optionalDependencies = {};
  const publishOrder = [];
  const tmpExtract = join(out, ".extract-tmp");

  for (const target of TARGETS) {
    const archivePath = findArchive(dist, target);
    if (!archivePath) {
      console.warn(`[stage] Skipping ${target.pkg} (no archive matching *${target.triple}.${target.archive})`);
      continue;
    }

    const binSource = extractBinary(archivePath, target.archive, target.bin, tmpExtract);
    const pkgDir = join(out, target.dir);
    const binDir = join(pkgDir, "bin");
    mkdirSync(binDir, { recursive: true });

    const binDest = join(binDir, target.bin);
    cpSync(binSource, binDest);
    if (!target.bin.endsWith(".exe")) chmodSync(binDest, 0o755);

    const pkgJson = {
      name: target.pkg,
      version,
      description: `Prebuilt native NyScope binary (${target.triple}).`,
      license: "MIT",
      author: "Nyverune <nyverune@proton.me>",
      homepage: "https://github.com/nyverune/nyscope#readme",
      repository: { type: "git", url: "git+https://github.com/nyverune/nyscope.git" },
      os: target.os,
      cpu: target.cpu,
      ...(target.libc ? { libc: target.libc } : {}),
      files: ["bin/", "README.md", "LICENSE"],
      preferUnplugged: true,
      publishConfig: { access: "public", provenance: true },
    };

    writeFileSync(join(pkgDir, "package.json"), JSON.stringify(pkgJson, null, 2) + "\n");
    writeFileSync(
      join(pkgDir, "README.md"),
      `# \`${target.pkg}\`\n\nPrebuilt native binary for \`${target.triple}\`, installed automatically by [\`@nyverune/nyscope\`](https://www.npmjs.com/package/@nyverune/nyscope).\n`
    );
    if (existsSync(licensePath)) cpSync(licensePath, join(pkgDir, "LICENSE"));

    optionalDependencies[target.pkg] = version;
    publishOrder.push(target.dir);
    console.log(`[stage] Prepared ${target.pkg}@${version}`);
  }

  rmSync(tmpExtract, { recursive: true, force: true });
  if (publishOrder.length === 0) {
    throw new Error(`No matching release archives found in '${dist}' for version ${version}`);
  }

  // Stage main @nyverune/nyscope package last
  const mainSrc = join(REPO_ROOT, "npm/nyscope");
  const mainOut = join(out, "nyscope");
  cpSync(mainSrc, mainOut, { recursive: true });
  if (existsSync(licensePath)) cpSync(licensePath, join(mainOut, "LICENSE"));
  chmodSync(join(mainOut, "bin/nyscope.mjs"), 0o755);

  const mainPkgPath = join(mainOut, "package.json");
  const mainPkg = JSON.parse(readFileSync(mainPkgPath, "utf8"));
  mainPkg.version = version;
  mainPkg.optionalDependencies = optionalDependencies;
  writeFileSync(mainPkgPath, JSON.stringify(mainPkg, null, 2) + "\n");

  publishOrder.push("nyscope");
  writeFileSync(
    join(out, "manifest.json"),
    JSON.stringify({ version, packages: publishOrder }, null, 2) + "\n"
  );
  console.log(`[stage] Prepared @nyverune/nyscope@${version} (${publishOrder.length} packages total)`);
}

main();
