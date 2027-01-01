export type Severity = "ok" | "warning" | "critical";

export type ThresholdMetric = "lines" | "code";

export type SortBy = "lines" | "code" | "bytes" | "ratio" | "path";

export interface ThresholdConfig {
  threshold_metric: ThresholdMetric;
  warn_lines: number;
  max_lines: number;
  warn_bytes: number;
  max_bytes: number;
}

export interface FileFinding {
  path: string;
  language: string;
  language_id: string;
  extension: string;
  lines: number;
  code_lines: number;
  blank_lines: number;
  comment_lines: number;
  bytes: number;
  longest_line_chars: number;
  severity: Severity;
  exceeded: string[];
  ratio: number;
  effective_thresholds: ThresholdConfig;
  matched_override?: string;
  delta_lines?: number;
}

export interface ScanSummary {
  files_scanned: number;
  files_ok: number;
  files_warn: number;
  files_crit: number;
  files_skipped: number;
  total_lines: number;
  total_code_lines: number;
  total_blank_lines: number;
  total_comment_lines: number;
  total_bytes: number;
}

export interface DirHotspot {
  path: string;
  depth: number;
  files: number;
  lines: number;
  code_lines: number;
  bytes: number;
  warn_files: number;
  crit_files: number;
  worst_severity: Severity;
}

export interface LanguageSummary {
  language: string;
  language_id: string;
  files: number;
  lines: number;
  code_lines: number;
  bytes: number;
  avg_lines: number;
  max_file_lines: number;
  largest_file: string;
  exceeded_files: number;
}

export interface FileMetrics {
  lines: number;
  code_lines: number;
  blank_lines: number;
  comment_lines: number;
  bytes: number;
  longest_line_chars: number;
}

export interface OutlineSection {
  line: number;
  label: string;
  span_lines: number;
}

export interface DeepFileDetails {
  metrics: FileMetrics;
  max_indent_spaces: number;
  long_lines_over_120: number;
  sections: OutlineSection[];
}

export interface ScanReport {
  schema_version: 1;
  title: string;
  root: string;
  thresholds: ThresholdConfig;
  summary: ScanSummary;
  files: FileFinding[];
}

export interface CheckReport {
  schema_version: 1;
  passed: boolean;
  strict: boolean;
  root: string;
  thresholds: ThresholdConfig;
  summary: ScanSummary;
  violations: FileFinding[];
}

export interface FileInspectReport {
  schema_version: 1;
  finding: FileFinding;
  details: DeepFileDetails;
}

export interface TreeReport {
  schema_version: 1;
  root: string;
  max_depth: number;
  summary: ScanSummary;
  directories: DirHotspot[];
}

export interface StatsReport {
  schema_version: 1;
  root: string;
  summary: ScanSummary;
  languages: LanguageSummary[];
}

export interface RunOptions {
  /** Working directory for `nyscope` execution. */
  cwd?: string;
  /** Override path to the native `nyscope` binary. */
  bin?: string;
  /** Explicit `.nyscope.toml` path (`--config`). */
  config?: string;
  /** Named profile from `.nyscope.toml` (`--profile`). */
  profile?: string;
  /** Bypass `[cli]` default flags (`--no-default-flags`). */
  noDefaultFlags?: boolean;
  /** Extra environment variables passed to the child process. */
  env?: Record<string, string | undefined>;
  /** Maximum stdout/stderr buffer in bytes (default: 16 MiB). */
  maxBuffer?: number;
}

export interface FilterOptions extends RunOptions {
  path?: string;
  changed?: boolean;
  staged?: boolean;
  changedRef?: string;
  onlyExceeded?: boolean;
  limit?: number;
  sort?: SortBy;
  metric?: ThresholdMetric;
  warnLines?: number;
  maxLines?: number;
}

export interface CheckOptions extends FilterOptions {
  strict?: boolean;
}

export interface TreeOptions extends FilterOptions {
  depth?: number;
}

export interface RunResult {
  code: number;
  stdout: string;
  stderr: string;
}

export declare const PLATFORM_PACKAGES: Readonly<
  Record<string, { readonly pkg: string; readonly bin: string }>
>;

export declare function resolveBinary(options?: Pick<RunOptions, "bin">): string;
export declare function run(args: string[], options?: RunOptions): Promise<RunResult>;
export declare function scan(options?: FilterOptions): Promise<ScanReport>;
export declare function check(options?: CheckOptions): Promise<CheckReport>;
export declare function top(count?: number, options?: FilterOptions): Promise<ScanReport>;
export declare function tree(options?: TreeOptions): Promise<TreeReport>;
export declare function stats(options?: FilterOptions): Promise<StatsReport>;
export declare function inspect(filePath: string, options?: RunOptions): Promise<FileInspectReport>;
export declare function aiDigest(
  subcommand: "inspect",
  filePath: string,
  options?: RunOptions
): Promise<string>;
export declare function aiDigest(
  subcommand?: "check" | "scan",
  options?: FilterOptions
): Promise<string>;
