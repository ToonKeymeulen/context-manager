use crate::macos::applescript;
use crate::models::WindowInfo;

pub fn scan_windows() -> Vec<WindowInfo> {
    applescript::list_all_windows().unwrap_or_default()
}
