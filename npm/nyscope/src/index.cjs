"use strict";

const { execFile } = require("node:child_process");
const { promisify } = require("node:util");
const { PLATFORM_PACKAGES, resolveBinary } = require("./resolve.cjs");

const execFileAsync = promisify(execFile);

function buildGlobalArgs(options = {}) {
  const args = [];
  if (options.config) args.push("--config", options.config);
  if (options.profile) args.push("--profile", options.profile);
  if (options.noDefaultFlags) args.push("--no-default-flags");
  return args;
}

function buildFilterArgs(options = {}) {
  const args = [];
  if (options.changed) args.push("--changed");
  if (options.staged) args.push("--staged");
  if (options.changedRef) args.push("--changed-ref", options.changedRef);
  if (options.onlyExceeded) args.push("--only-exceeded");
  if (options.limit !== undefined) args.push("--limit", String(options.limit));
  if (options.sort) args.push("--sort", options.sort);
  if (options.metric) args.push("--metric", options.metric);
  if (options.warnLines !== undefined) args.push("--warn-lines", String(options.warnLines));
  if (options.maxLines !== undefined) args.push("--max-lines", String(options.maxLines));
  return args;
}

async function run(args, options = {}) {
  const bin = resolveBinary(options);
  const fullArgs = [...buildGlobalArgs(options), ...args];
  try {
    const { stdout, stderr } = await execFileAsync(bin, fullArgs, {
      cwd: options.cwd,
      env: options.env ? { ...process.env, ...options.env } : process.env,
      maxBuffer: options.maxBuffer ?? 16 * 1024 * 1024,
      windowsHide: true,
    });
    return { code: 0, stdout, stderr };
  } catch (err) {
    if (err && typeof err === "object" && "code" in err && typeof err.code === "number") {
      return {
        code: err.code,
        stdout: String(err.stdout ?? ""),
        stderr: String(err.stderr ?? ""),
      };
    }
    throw err;
  }
}

async function runJson(args, options = {}) {
  const res = await run([...args, "--format", "json"], options);
  const raw = res.stdout.trim();
  if (!raw) {
    throw new Error(res.stderr.trim() || `nyscope exited with code ${res.code} and empty output`);
  }
  return { data: JSON.parse(raw), code: res.code };
}

async function scan(options = {}) {
  const args = ["scan", ...buildFilterArgs(options)];
  if (options.path) args.push(options.path);
  const { data } = await runJson(args, options);
  return data;
}

async function check(options = {}) {
  const args = ["check", ...buildFilterArgs(options)];
  if (options.strict) args.push("--strict");
  if (options.path) args.push(options.path);
  const { data } = await runJson(args, options);
  return data;
}

async function top(count = 10, options = {}) {
  const args = ["top", String(count), ...buildFilterArgs(options)];
  if (options.path) args.push(options.path);
  const { data } = await runJson(args, options);
  return data;
}

async function tree(options = {}) {
  const args = ["tree", ...buildFilterArgs(options)];
  if (options.depth !== undefined) args.push("--depth", String(options.depth));
  if (options.path) args.push(options.path);
  const { data } = await runJson(args, options);
  return data;
}

async function stats(options = {}) {
  const args = ["stats", ...buildFilterArgs(options)];
  if (options.path) args.push(options.path);
  const { data } = await runJson(args, options);
  return data;
}

async function inspect(filePath, options = {}) {
  const { data } = await runJson(["inspect", filePath], options);
  return data;
}

async function aiDigest(subcommand = "check", targetOrOptions = {}, maybeOptions = {}) {
  let args;
  let options;
  if (typeof targetOrOptions === "string") {
    args = [subcommand, targetOrOptions, "--ai"];
    options = maybeOptions;
  } else {
    options = targetOrOptions;
    args = [subcommand, ...buildFilterArgs(options), "--ai"];
  }
  const res = await run(args, options);
  return res.stdout.trim();
}

module.exports = {
  PLATFORM_PACKAGES,
  resolveBinary,
  run,
  scan,
  check,
  top,
  tree,
  stats,
  inspect,
  aiDigest,
};
