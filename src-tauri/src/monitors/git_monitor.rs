use std::process::Command;

use crate::models::GitStatus;

pub fn get_git_status(dir: &str) -> Option<GitStatus> {
    let branch = get_branch(dir)?;

    let (staged, modified, untracked) = get_file_counts(dir);
    let (ahead, behind) = get_ahead_behind(dir);

    Some(GitStatus {
        branch,
        staged,
        modified,
        untracked,
        ahead,
        behind,
    })
}

fn get_branch(dir: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(dir)
        .output()
        .ok()?;

    if output.status.success() {
        let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if branch.is_empty() {
            None
        } else {
            Some(branch)
        }
    } else {
        None
    }
}

fn get_file_counts(dir: &str) -> (u32, u32, u32) {
    let output = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(dir)
        .output();

    let output = match output {
        Ok(o) if o.status.success() => o,
        _ => return (0, 0, 0),
    };

    let text = String::from_utf8_lossy(&output.stdout);
    let mut staged = 0u32;
    let mut modified = 0u32;
    let mut untracked = 0u32;

    for line in text.lines() {
        if line.len() < 2 {
            continue;
        }
        let bytes = line.as_bytes();
        let index = bytes[0];
        let worktree = bytes[1];

        if index == b'?' {
            untracked += 1;
        } else {
            if index != b' ' && index != b'?' {
                staged += 1;
            }
            if worktree != b' ' && worktree != b'?' {
                modified += 1;
            }
        }
    }

    (staged, modified, untracked)
}

fn get_ahead_behind(dir: &str) -> (u32, u32) {
    let output = Command::new("git")
        .args(["rev-list", "--left-right", "--count", "HEAD...@{upstream}"])
        .current_dir(dir)
        .output();

    let output = match output {
        Ok(o) if o.status.success() => o,
        _ => return (0, 0),
    };

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.len() == 2 {
        let ahead = parts[0].parse().unwrap_or(0);
        let behind = parts[1].parse().unwrap_or(0);
        (ahead, behind)
    } else {
        (0, 0)
    }
}
