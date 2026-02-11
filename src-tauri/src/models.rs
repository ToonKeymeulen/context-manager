use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ─── Persisted Configuration ─────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub base_directory: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        let home = dirs::home_dir()
            .map(|h| h.join("Documents/Code").to_string_lossy().to_string())
            .unwrap_or_else(|| "/tmp".to_string());
        Self {
            base_directory: home,
        }
    }
}

// ─── Auto-Discovered Context ────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub id: String,
    pub repo_name: String,
    pub repo_path: String,
    pub current_branch: String,
    pub git_status: Option<GitStatus>,
    pub claude_sessions: Vec<ClaudeSession>,
    pub terminal_sessions: Vec<TerminalSession>,
    pub matched_windows: Vec<WindowInfo>,
    pub is_active: bool,
    pub last_activity_at: DateTime<Utc>,
    pub needs_attention: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeSession {
    pub pid: u32,
    pub status: SessionStatus,
    pub cpu_usage: f32,
    pub cwd: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalSession {
    pub pid: u32,
    pub name: String,
    pub status: SessionStatus,
    pub cwd: Option<String>,
    pub cpu_usage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitStatus {
    pub branch: String,
    pub staged: u32,
    pub modified: u32,
    pub untracked: u32,
    pub ahead: u32,
    pub behind: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum SessionStatus {
    Idle,
    Running,
    WaitingForInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    pub app_name: String,
    pub title: String,
    pub is_visible: bool,
}
