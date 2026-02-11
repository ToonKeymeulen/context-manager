use std::sync::Mutex;

use tauri::State;

use crate::models::Task;
use crate::state::AppState;

#[tauri::command]
pub fn get_tasks_with_status(state: State<'_, Mutex<AppState>>) -> Vec<Task> {
    let state = state.lock().unwrap();
    state.tasks.clone()
}
