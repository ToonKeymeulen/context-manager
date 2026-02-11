mod commands;
mod macos;
mod models;
mod monitors;
mod persistence;
mod state;

use std::sync::Mutex;

use tauri::Manager;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(AppState::default()))
        .invoke_handler(tauri::generate_handler![
            commands::tasks::get_tasks,
            commands::tasks::create_task,
            commands::tasks::update_task,
            commands::tasks::delete_task,
            commands::tasks::activate_task,
            commands::tasks::reorder_task,
            commands::windows::list_windows,
            commands::windows::focus_windows_matching,
            commands::windows::minimize_non_matching,
            commands::monitoring::get_tasks_with_status,
        ])
        .setup(|app| {
            // Load persisted tasks into state
            let tasks = persistence::load_tasks();
            let state = app.state::<Mutex<AppState>>();
            {
                let mut s = state.lock().unwrap();
                s.tasks = tasks;
            }

            // Start background monitors
            monitors::start_background_monitors(app.handle().clone());

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
