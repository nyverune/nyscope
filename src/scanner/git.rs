//! Git-aware `--changed`, `--changed-ref`, and `--staged` file scoping with net line deltas.

use nyrui::prelude::AppError;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Map of canonicalized changed/staged file paths to their optional net line delta
/// (`added - removed` from `git diff --numstat`; `None` for untracked files until measured).
pub(crate) type GitFileDeltas = HashMap<PathBuf, Option<i64>>;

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

fn parse_numstat(repo_root: &Path, stdout: &str, out: &mut GitFileDeltas) {
    for line in stdout.lines() {
        let mut parts = line.splitn(3, '\t');
        let (Some(add_raw), Some(del_raw), Some(path_raw)) =
            (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let target = parse_numstat_path(path_raw.trim());
        let Ok(canon) = repo_root.join(target).canonicalize() else {
            continue;
        };
        let delta = match (add_raw.parse::<i64>(), del_raw.parse::<i64>()) {
            (Ok(added), Ok(deleted)) => Some(added - deleted),
            _ => None,
        };
        out.insert(canon, delta);
    }
}

/// Resolves rename notation in `git diff --numstat` paths (e.g. `a/{old => new}.rs` or `old => new`).
fn parse_numstat_path(raw: &str) -> String {
    let trimmed = raw.trim_matches('"');
    if let (Some(open), Some(close)) = (trimmed.find('{'), trimmed.find('}'))
        && open < close
        && let Some((_, new_part)) = trimmed[open + 1..close].split_once(" => ")
    {
        return format!("{}{}{}", &trimmed[..open], new_part, &trimmed[close + 1..]);
    }
    if let Some((_, new_path)) = trimmed.rsplit_once(" => ") {
        return new_path.to_string();
    }
    trimmed.to_string()
}

pub(crate) fn collect_git_staged_files(root: &Path) -> Result<GitFileDeltas, AppError> {
    let repo_root = resolve_git_repo_root(root, "--staged")?;
    let out = Command::new("git")
        .arg("-C")
        .arg(&repo_root)
        .args(["diff", "--cached", "--numstat", "--diff-filter=ACMRT"])
        .output()
        .map_err(|err| AppError::external(format!("git diff --cached failed: {err}")))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(AppError::external(format!(
            "git diff --cached failed: {}",
            stderr.trim()
        )));
    }
    let mut staged = HashMap::new();
    parse_numstat(
        &repo_root,
        &String::from_utf8_lossy(&out.stdout),
        &mut staged,
    );
    Ok(staged)
}

pub(crate) fn collect_git_changed_files(
    root: &Path,
    git_ref: &str,
) -> Result<GitFileDeltas, AppError> {
    let repo_root = resolve_git_repo_root(root, "--changed")?;
    let mut changed = HashMap::new();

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
            if let Ok(canon) = repo_root.join(target).canonicalize() {
                changed.entry(canon).or_insert(None);
            }
        }

        // Attach exact working-tree diff deltas against HEAD when HEAD exists.
        if let Ok(diff_out) = Command::new("git")
            .arg("-C")
            .arg(&repo_root)
            .args(["diff", "HEAD", "--numstat", "--diff-filter=ACMRT"])
            .output()
            && diff_out.status.success()
        {
            parse_numstat(
                &repo_root,
                &String::from_utf8_lossy(&diff_out.stdout),
                &mut changed,
            );
        }
    } else {
        let out = Command::new("git")
            .arg("-C")
            .arg(&repo_root)
            .args(["diff", "--numstat", "--diff-filter=ACMRT", git_ref.trim()])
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
        parse_numstat(
            &repo_root,
            &String::from_utf8_lossy(&out.stdout),
            &mut changed,
        );
    }

    Ok(changed)
}
