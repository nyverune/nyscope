//! Git-aware `--changed` / `--changed-ref` file scoping.

use nyrui::prelude::AppError;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn collect_git_changed_files(
    root: &Path,
    git_ref: &str,
) -> Result<HashSet<PathBuf>, AppError> {
    let toplevel_out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|err| AppError::external(format!("failed to invoke git: {err}")))?;
    if !toplevel_out.status.success() {
        return Err(AppError::not_found(format!(
            "`{}` is not inside a Git repository (required for `--changed`)",
            root.display()
        )));
    }
    let repo_root = PathBuf::from(String::from_utf8_lossy(&toplevel_out.stdout).trim());
    let mut changed = HashSet::new();

    if git_ref.trim().is_empty() {
        let out = Command::new("git")
            .arg("-C")
            .arg(&repo_root)
            .args(["status", "--porcelain", "-uall"])
            .output()
            .map_err(|err| AppError::external(format!("git status failed: {err}")))?;
        if !out.status.success() {
            return Err(AppError::external("git status returned non-zero status"));
        }
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if line.len() < 4 {
                continue;
            }
            let raw_path = line[3..].trim();
            let target = raw_path
                .rsplit_once(" -> ")
                .map_or(raw_path, |(_, new_p)| new_p)
                .trim_matches('"');
            let full = repo_root.join(target);
            if let Ok(canon) = full.canonicalize() {
                changed.insert(canon);
            }
        }
    } else {
        let out = Command::new("git")
            .arg("-C")
            .arg(&repo_root)
            .args(["diff", "--name-only", "--diff-filter=ACMRT", git_ref.trim()])
            .output()
            .map_err(|err| AppError::external(format!("git diff failed: {err}")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(AppError::external(format!(
                "git diff `{}` failed: {}",
                git_ref.trim(),
                stderr.trim()
            )));
        }
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let full = repo_root.join(trimmed);
            if let Ok(canon) = full.canonicalize() {
                changed.insert(canon);
            }
        }
    }

    Ok(changed)
}
