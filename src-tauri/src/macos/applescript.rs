use std::process::Command;

use crate::models::WindowInfo;

fn run_applescript(script: &str) -> Result<String, String> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|e| format!("Failed to run osascript: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("AppleScript error: {}", stderr))
    }
}

fn run_applescript_multiline(lines: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("osascript");
    for line in lines {
        cmd.arg("-e").arg(*line);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Failed to run osascript: {}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("AppleScript error: {}", stderr))
    }
}

pub fn list_all_windows() -> Result<Vec<WindowInfo>, String> {
    let script_lines = &[
        "tell application \"System Events\"",
        "  set windowList to \"\"",
        "  repeat with proc in (every application process whose visible is true)",
        "    set appName to name of proc",
        "    try",
        "      repeat with w in (every window of proc)",
        "        set windowList to windowList & appName & \"|||\" & (name of w) & \"\n\"",
        "      end repeat",
        "    end try",
        "  end repeat",
        "  return windowList",
        "end tell",
    ];

    let raw = run_applescript_multiline(script_lines)?;
    let windows = raw
        .lines()
        .filter(|s| !s.is_empty())
        .filter_map(|entry| {
            let parts: Vec<&str> = entry.splitn(2, "|||").collect();
            if parts.len() == 2 {
                Some(WindowInfo {
                    app_name: parts[0].to_string(),
                    title: parts[1].to_string(),
                    is_visible: true,
                })
            } else {
                None
            }
        })
        .collect();

    Ok(windows)
}

pub fn focus_windows_by_pattern(pattern: &str) -> Result<u32, String> {
    let pattern_lower = pattern.to_lowercase();
    let windows = list_all_windows()?;
    let mut focused = 0u32;

    for win in &windows {
        if win.title.to_lowercase().contains(&pattern_lower)
            || win.app_name.to_lowercase().contains(&pattern_lower)
        {
            // Activate the application to bring it to front
            let activate_script = format!(
                "tell application \"{}\" to activate",
                escape_applescript_string(&win.app_name)
            );
            let _ = run_applescript(&activate_script);

            // Raise the specific window
            let raise_script = format!(
                concat!(
                    "tell application \"System Events\" to tell process \"{}\"",
                    " to perform action \"AXRaise\" of (first window whose name is \"{}\")"
                ),
                escape_applescript_string(&win.app_name),
                escape_applescript_string(&win.title)
            );
            let _ = run_applescript(&raise_script);

            focused += 1;
        }
    }
    Ok(focused)
}

pub fn minimize_except_patterns(patterns: &[String]) -> Result<u32, String> {
    let windows = list_all_windows()?;
    let mut minimized = 0u32;

    for win in &windows {
        let matches_any = patterns.iter().any(|p| {
            let p_lower = p.to_lowercase();
            win.title.to_lowercase().contains(&p_lower)
                || win.app_name.to_lowercase().contains(&p_lower)
        });

        if !matches_any && win.app_name != "Context Stack Manager" {
            let script = format!(
                concat!(
                    "tell application \"System Events\" to tell process \"{}\"",
                    " to set miniaturized of (first window whose name is \"{}\") to true"
                ),
                escape_applescript_string(&win.app_name),
                escape_applescript_string(&win.title)
            );
            if run_applescript(&script).is_ok() {
                minimized += 1;
            }
        }
    }
    Ok(minimized)
}

fn escape_applescript_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
