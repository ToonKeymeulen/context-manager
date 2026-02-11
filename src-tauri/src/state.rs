use crate::models::{AppConfig, Context};

#[derive(Default)]
pub struct AppState {
    pub config: AppConfig,
    pub contexts: Vec<Context>,
    pub active_context_id: Option<String>,
}
