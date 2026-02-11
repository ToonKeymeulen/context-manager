use std::fs;

/// Scans the given base directory (one level deep) for directories
/// that contain a `.git/` subdirectory.
/// Returns a sorted Vec of absolute path strings.
pub fn scan_for_repos(base_dir: &str) -> Vec<String> {
    let base = std::path::Path::new(base_dir);
    if !base.is_dir() {
        return Vec::new();
    }

    let entries = match fs::read_dir(base) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };

    let mut repos: Vec<String> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.is_dir() && path.join(".git").is_dir() {
                path.to_str().map(|s| s.to_string())
            } else {
                None
            }
        })
        .collect();

    repos.sort();
    repos
}
