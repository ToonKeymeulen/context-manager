pub mod git_monitor;
pub mod process_monitor;
pub mod repo_scanner;
pub mod window_monitor;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;
use std::time::Duration;

use chrono::Utc;
use tauri::{AppHandle, Emitter, Manager};

use crate::models::{Context, SessionStatus};
use crate::state::AppState;

pub fn start_background_monitors(app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(4));
        loop {
            interval.tick().await;

            let handle = app_handle.clone();
            let contexts = tokio::task::spawn_blocking(move || discover_contexts(&handle)).await;

            if let Ok(contexts) = contexts {
                // Store in state
                let state = app_handle.state::<Mutex<AppState>>();
                {
                    let mut s = state.lock().unwrap();
                    s.contexts = contexts.clone();
                }

                // Emit to frontend — one event with the full sorted list
                let _ = app_handle.emit("contexts-updated", &contexts);
            }
        }
    });
}

fn make_context_id(repo_path: &str) -> String {
    let mut hasher = DefaultHasher::new();
    repo_path.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn discover_contexts(handle: &AppHandle) -> Vec<Context> {
    // 1. Read config from state
    let (base_dir, active_context_id) = {
        let state = handle.state::<Mutex<AppState>>();
        let s = state.lock().unwrap();
        (s.config.base_directory.clone(), s.active_context_id.clone())
    };

    // 2. Scan for repos (one level deep)
    let repo_paths = repo_scanner::scan_for_repos(&base_dir);

    // 3. Scan all processes once (expensive — do it once, not per repo)
    let (claude_procs, shell_procs) = process_monitor::scan_all_processes();

    // 4. Scan all windows once (expensive AppleScript call)
    let all_windows = window_monitor::scan_windows();

    // 5. Build contexts
    let now = Utc::now();
    let mut contexts: Vec<Context> = Vec::new();

    for repo_path in &repo_paths {
        let repo_name = std::path::Path::new(repo_path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let id = make_context_id(repo_path);

        // Git status for this repo
        let git_status = git_monitor::get_git_status(repo_path);
        let current_branch = git_status
            .as_ref()
            .map(|g| g.branch.clone())
            .unwrap_or_else(|| "unknown".to_string());

        // Match Claude sessions by CWD starting with this repo path
        let claude_sessions: Vec<_> = claude_procs
            .iter()
            .filter(|c| c.cwd.starts_with(repo_path))
            .cloned()
            .collect();

        // Match terminal sessions by CWD starting with this repo path
        let terminal_sessions: Vec<_> = shell_procs
            .iter()
            .filter(|t| {
                t.cwd
                    .as_ref()
                    .map(|c| c.starts_with(repo_path))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();

        // Match windows by repo directory name in title
        let repo_name_lower = repo_name.to_lowercase();
        let matched_windows: Vec<_> = all_windows
            .iter()
            .filter(|w| w.title.to_lowercase().contains(&repo_name_lower))
            .cloned()
            .collect();

        // Compute needs_attention: any Claude session waiting for input
        let needs_attention = claude_sessions
            .iter()
            .any(|c| c.status == SessionStatus::WaitingForInput);

        // Compute last_activity_at from Claude sessions
        let has_active_claude = claude_sessions.iter().any(|c| {
            c.status == SessionStatus::Running || c.status == SessionStatus::WaitingForInput
        });
        let last_activity_at = if has_active_claude {
            now
        } else {
            now - chrono::Duration::hours(1)
        };

        let is_active = active_context_id
            .as_ref()
            .map(|aid| *aid == id)
            .unwrap_or(false);

        contexts.push(Context {
            id,
            repo_name,
            repo_path: repo_path.clone(),
            current_branch,
            git_status,
            claude_sessions,
            terminal_sessions,
            matched_windows,
            is_active,
            last_activity_at,
            needs_attention,
        });
    }

    // Sort: active first, then needs_attention, then by last_activity_at desc
    contexts.sort_by(|a, b| {
        b.is_active
            .cmp(&a.is_active)
            .then(b.needs_attention.cmp(&a.needs_attention))
            .then(b.last_activity_at.cmp(&a.last_activity_at))
    });

    contexts
}
