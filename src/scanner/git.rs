//! Git-aware `--changed`, `--changed-ref`, and `--staged` file scoping.

use nyrui::prelude::AppError;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn resolve_git_repo_root(root: &Path, flag_name: &str) -> Result<PathBuf, AppError> {
    let toplevel_out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|err| AppError::external(format!("failed to invoke git: {err}")))?;
    if !toplevel_out.status.success() {
        return Err(AppError::not_found(format!(
            "`{}` is not inside a Git repository (required for `{flag_name}`)",
            root.display()
        )));
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&toplevel_out.stdout).trim(),
    ))
}

pub(crate) fn collect_git_staged_files(root: &Path) -> Result<HashSet<PathBuf>, AppError> {
    let repo_root = resolve_git_repo_root(root, "--staged")?;
    let out = Command::new("git")
        .arg("-C")
        .arg(&repo_root)
        .args(["diff", "--cached", "--name-only", "--diff-filter=ACMRT"])
        .output()
        .map_err(|err| AppError::external(format!("git diff --cached failed: {err}")))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(AppError::external(format!(
            "git diff --cached failed: {}",
            stderr.trim()
        )));
    }
    let mut staged = HashSet::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(canon) = repo_root.join(trimmed).canonicalize() {
            staged.insert(canon);
        }
    }
    Ok(staged)
}

pub(crate) fn collect_git_changed_files(
    root: &Path,
    git_ref: &str,
) -> Result<HashSet<PathBuf>, AppError> {
    let repo_root = resolve_git_repo_root(root, "--changed")?;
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
