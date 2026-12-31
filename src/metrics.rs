//! Fast streaming line, code/blank/comment, byte-size, and lightweight structural outline metrics.

use crate::lang::{CommentSyntax, LanguageSpec, detect_language};
use serde::Serialize;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

/// Line and byte measurements computed for a single source file.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct FileMetrics {
    /// Total line count (`code + blank + comment`).
    pub lines: usize,
    /// Non-blank, non-comment code lines.
    pub code_lines: usize,
    /// Whitespace-only or empty lines.
    pub blank_lines: usize,
    /// Pure comment lines (single-line or block comments).
    pub comment_lines: usize,
    /// File size in bytes on disk.
    pub bytes: u64,
    /// Character length of the longest line in the file.
    pub longest_line_chars: usize,
}

/// A lightweight top-level symbol or section marker discovered in a source file
/// to help humans and AI agents spot natural refactoring boundaries.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OutlineSection {
    /// 1-based line number where this section/declaration starts.
    pub line: usize,
    /// Concise cleaned declaration header (truncated to 72 chars).
    pub label: String,
    /// Approximate line span until the next top-level section or EOF.
    pub span_lines: usize,
}

/// Deep structural inspection details for a single file (`nyscope inspect <file>` & TUI Inspector).
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DeepFileDetails {
    /// Core line and byte metrics.
    pub metrics: FileMetrics,
    /// Maximum observed leading indentation (in spaces, tab = 4 spaces).
    pub max_indent_spaces: usize,
    /// Number of lines longer than 120 characters.
    pub long_lines_over_120: usize,
    /// Top-level sections / declarations with approximate line spans.
    pub sections: Vec<OutlineSection>,
}

/// Result of measuring a file: `Ok(None)` indicates a skipped binary file.
pub fn measure_file(
    path: &Path,
    lang: LanguageSpec,
    skip_binary: bool,
) -> io::Result<Option<FileMetrics>> {
    let mut file = File::open(path)?;
    let bytes = file.metadata()?.len();

    if bytes == 0 {
        return Ok(Some(FileMetrics::default()));
    }

    // Binary probe: check for NUL byte in first 8 KiB
    let mut probe = [0u8; 8192];
    let probe_len = file.read(&mut probe)?;
    if skip_binary && probe[..probe_len].contains(&0) {
        return Ok(None);
    }

    let mut reader = BufReader::new(io::Cursor::new(&probe[..probe_len]).chain(file));
    let metrics = count_reader(&mut reader, lang.comments, bytes)?;
    Ok(Some(metrics))
}

fn count_reader<R: BufRead>(
    reader: &mut R,
    comments: CommentSyntax,
    bytes: u64,
) -> io::Result<FileMetrics> {
    let mut metrics = FileMetrics {
        bytes,
        ..FileMetrics::default()
    };
    let mut in_block_comment = false;
    let mut raw_buf = Vec::with_capacity(256);

    loop {
        raw_buf.clear();
        let n = reader.read_until(b'\n', &mut raw_buf)?;
        if n == 0 {
            break;
        }
        metrics.lines += 1;

        let line = String::from_utf8_lossy(&raw_buf);
        let stripped = line.trim_end_matches(['\r', '\n']);
        let char_len = stripped.chars().count();
        if char_len > metrics.longest_line_chars {
            metrics.longest_line_chars = char_len;
        }

        let trimmed = stripped.trim();
        if trimmed.is_empty() {
            metrics.blank_lines += 1;
            continue;
        }

        if in_block_comment {
            metrics.comment_lines += 1;
            if let Some((_, end_tok)) = comments.block
                && trimmed.contains(end_tok)
            {
                in_block_comment = false;
            }
            continue;
        }

        if let Some(line_tok) = comments.line
            && trimmed.starts_with(line_tok)
        {
            metrics.comment_lines += 1;
            continue;
        }

        if let Some((start_tok, end_tok)) = comments.block
            && trimmed.starts_with(start_tok)
        {
            metrics.comment_lines += 1;
            let after_start = &trimmed[start_tok.len()..];
            if !after_start.contains(end_tok) {
                in_block_comment = true;
            }
            continue;
        }

        metrics.code_lines += 1;
    }

    Ok(metrics)
}

/// Computes deep structural metrics and a lightweight top-level section outline for `path`.
pub fn inspect_file_deep(path: &Path) -> io::Result<DeepFileDetails> {
    let lang = detect_language(path);
    let content_bytes = std::fs::read(path)?;
    let bytes = content_bytes.len() as u64;
    let text = String::from_utf8_lossy(&content_bytes);

    let mut cursor = io::Cursor::new(content_bytes.as_slice());
    let metrics = count_reader(&mut cursor, lang.comments, bytes)?;

    let mut max_indent_spaces = 0usize;
    let mut long_lines_over_120 = 0usize;
    let mut raw_sections: Vec<(usize, String)> = Vec::new();

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let char_len = line.chars().count();
        if char_len > 120 {
            long_lines_over_120 += 1;
        }
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let indent: usize = line
                .chars()
                .take_while(|c| matches!(c, ' ' | '\t'))
                .map(|c| if c == '\t' { 4 } else { 1 })
                .sum();
            if indent > max_indent_spaces {
                max_indent_spaces = indent;
            }
            if indent <= 4 && is_outline_heading(trimmed, lang.id) {
                let compact = compact_label(trimmed, 72);
                raw_sections.push((line_no, compact));
            }
        }
    }

    let total_lines = metrics.lines;
    let mut sections = Vec::with_capacity(raw_sections.len());
    for (i, (start_line, label)) in raw_sections.iter().enumerate() {
        let next_start = raw_sections.get(i + 1).map_or(total_lines + 1, |(l, _)| *l);
        let span_lines = next_start.saturating_sub(*start_line);
        sections.push(OutlineSection {
            line: *start_line,
            label: label.clone(),
            span_lines,
        });
    }

    Ok(DeepFileDetails {
        metrics,
        max_indent_spaces,
        long_lines_over_120,
        sections,
    })
}

fn is_outline_heading(trimmed: &str, lang_id: &str) -> bool {
    match lang_id {
        "rust" => {
            trimmed.starts_with("pub fn ")
                || trimmed.starts_with("pub async fn ")
                || trimmed.starts_with("fn ")
                || trimmed.starts_with("async fn ")
                || trimmed.starts_with("pub struct ")
                || trimmed.starts_with("struct ")
                || trimmed.starts_with("pub enum ")
                || trimmed.starts_with("enum ")
                || trimmed.starts_with("pub trait ")
                || trimmed.starts_with("trait ")
                || trimmed.starts_with("impl ")
                || trimmed.starts_with("impl<")
                || trimmed.starts_with("mod ")
                || trimmed.starts_with("pub mod ")
        }
        "typescript" | "tsx" | "javascript" | "jsx" => {
            trimmed.starts_with("export function ")
                || trimmed.starts_with("export async function ")
                || trimmed.starts_with("export default function ")
                || trimmed.starts_with("export class ")
                || trimmed.starts_with("export interface ")
                || trimmed.starts_with("export type ")
                || trimmed.starts_with("function ")
                || trimmed.starts_with("async function ")
                || trimmed.starts_with("class ")
        }
        "python" => {
            trimmed.starts_with("def ")
                || trimmed.starts_with("async def ")
                || trimmed.starts_with("class ")
        }
        "go" => trimmed.starts_with("func ") || trimmed.starts_with("type "),
        "markdown" => trimmed.starts_with("# ") || trimmed.starts_with("## "),
        _ => {
            trimmed.starts_with("function ")
                || trimmed.starts_with("class ")
                || trimmed.starts_with("def ")
                || trimmed.starts_with("func ")
                || trimmed.starts_with("struct ")
        }
    }
}

fn compact_label(trimmed: &str, max_chars: usize) -> String {
    let clean = trimmed
        .trim_end_matches(['{', ':', ';'])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let count = clean.chars().count();
    if count <= max_chars {
        clean
    } else {
        let mut s: String = clean.chars().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}
