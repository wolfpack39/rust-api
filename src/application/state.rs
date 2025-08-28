use std::sync::Arc;

use crate::{application::config::Config, infrastructure::database::DatabasePool};

pub type SharedState = Arc<AppState>;

pub struct AppState {
    pub config: Config,
    pub db_pool: DatabasePool
}