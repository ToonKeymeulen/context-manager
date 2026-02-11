use crate::macos::applescript;
use crate::models::WindowInfo;

#[tauri::command]
pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
    applescript::list_all_windows()
}

#[tauri::command]
pub fn focus_windows_matching(pattern: String) -> Result<u32, String> {
    applescript::focus_windows_by_pattern(&pattern)
}

#[tauri::command]
pub fn minimize_non_matching(patterns: Vec<String>) -> Result<u32, String> {
    applescript::minimize_except_patterns(&patterns)
}
