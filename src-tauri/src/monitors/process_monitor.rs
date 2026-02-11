use sysinfo::{ProcessRefreshKind, System, UpdateKind};

use crate::models::{ClaudeSession, SessionStatus, TerminalSession};

/// Scans all running processes and returns:
/// - Claude Code sessions (matched by executable path or name containing "claude")
/// - Shell sessions (zsh, bash, fish)
///
/// The caller matches CWDs to repo paths.
pub fn scan_all_processes() -> (Vec<ClaudeSession>, Vec<TerminalSession>) {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::new()
            .with_cpu()
            .with_cwd(UpdateKind::Always),
    );

    let mut claude_sessions = Vec::new();
    let mut terminal_sessions = Vec::new();

    for (_pid, process) in sys.processes() {
        let cwd = match process.cwd() {
            Some(p) => p.to_string_lossy().to_string(),
            None => continue,
        };

        if cwd.is_empty() || cwd == "/" {
            continue;
        }

        let name = process.name().to_string_lossy().to_string();
        let exe_path = process
            .exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let cpu = process.cpu_usage();
        let pid = process.pid().as_u32();

        // Detect Claude Code by executable path or process name
        let is_claude =
            exe_path.to_lowercase().contains("claude") || name.to_lowercase() == "claude";

        if is_claude {
            let status = if cpu > 1.0 {
                SessionStatus::Running
            } else {
                SessionStatus::WaitingForInput
            };

            claude_sessions.push(ClaudeSession {
                pid,
                status,
                cpu_usage: cpu,
                cwd,
            });
        } else if is_shell_process(&name) {
            let status = if cpu > 0.5 {
                SessionStatus::Running
            } else {
                SessionStatus::Idle
            };

            terminal_sessions.push(TerminalSession {
                pid,
                name,
                status,
                cwd: Some(cwd),
                cpu_usage: cpu,
            });
        }
    }

    (claude_sessions, terminal_sessions)
}

fn is_shell_process(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower == "zsh"
        || lower == "bash"
        || lower == "fish"
        || lower == "sh"
        || lower.starts_with("zsh")
        || lower.starts_with("bash")
}
