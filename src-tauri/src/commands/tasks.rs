use std::sync::Mutex;

use chrono::Utc;
use tauri::State;

use crate::models::Task;
use crate::persistence;
use crate::state::AppState;

#[tauri::command]
pub fn get_tasks(state: State<'_, Mutex<AppState>>) -> Vec<Task> {
    let state = state.lock().unwrap();
    state.tasks.clone()
}

#[tauri::command]
pub fn create_task(
    name: String,
    working_directory: String,
    description: Option<String>,
    branch_pattern: Option<String>,
    window_title_patterns: Option<Vec<String>>,
    state: State<'_, Mutex<AppState>>,
) -> Task {
    let mut task = Task::new(name, working_directory);
    task.description = description;
    task.branch_pattern = branch_pattern;
    if let Some(patterns) = window_title_patterns {
        task.window_title_patterns = patterns;
    }

    let mut state = state.lock().unwrap();
    state.tasks.push(task.clone());
    persistence::save_tasks(&state.tasks);
    task
}

#[tauri::command]
pub fn update_task(
    id: String,
    name: Option<String>,
    description: Option<String>,
    working_directory: Option<String>,
    branch_pattern: Option<String>,
    window_title_patterns: Option<Vec<String>>,
    state: State<'_, Mutex<AppState>>,
) -> Result<Task, String> {
    let mut state = state.lock().unwrap();
    let task = state
        .tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("Task {} not found", id))?;

    if let Some(n) = name {
        task.name = n;
    }
    if let Some(d) = description {
        task.description = Some(d);
    }
    if let Some(w) = working_directory {
        task.working_directory = w;
    }
    if let Some(b) = branch_pattern {
        task.branch_pattern = Some(b);
    }
    if let Some(p) = window_title_patterns {
        task.window_title_patterns = p;
    }
    task.last_active_at = Utc::now();

    let updated = task.clone();
    persistence::save_tasks(&state.tasks);
    Ok(updated)
}

#[tauri::command]
pub fn delete_task(
    id: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let mut state = state.lock().unwrap();
    let initial_len = state.tasks.len();
    state.tasks.retain(|t| t.id != id);
    if state.tasks.len() == initial_len {
        return Err(format!("Task {} not found", id));
    }
    persistence::save_tasks(&state.tasks);
    Ok(())
}

#[tauri::command]
pub fn activate_task(
    id: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<Task, String> {
    let mut state = state.lock().unwrap();

    // Deactivate all tasks first
    for task in state.tasks.iter_mut() {
        task.is_active = false;
    }

    // Activate the target task and move it to the front
    let pos = state
        .tasks
        .iter()
        .position(|t| t.id == id)
        .ok_or_else(|| format!("Task {} not found", id))?;

    let mut task = state.tasks.remove(pos);
    task.is_active = true;
    task.last_active_at = Utc::now();
    state.tasks.insert(0, task);

    let activated = state.tasks[0].clone();
    persistence::save_tasks(&state.tasks);
    Ok(activated)
}

#[tauri::command]
pub fn reorder_task(
    id: String,
    new_index: usize,
    state: State<'_, Mutex<AppState>>,
) -> Result<Vec<Task>, String> {
    let mut state = state.lock().unwrap();
    let pos = state
        .tasks
        .iter()
        .position(|t| t.id == id)
        .ok_or_else(|| format!("Task {} not found", id))?;

    let task = state.tasks.remove(pos);
    let insert_at = new_index.min(state.tasks.len());
    state.tasks.insert(insert_at, task);

    persistence::save_tasks(&state.tasks);
    Ok(state.tasks.clone())
}
