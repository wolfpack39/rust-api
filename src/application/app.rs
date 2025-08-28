use std::sync::Arc;

use crate::api::server;
use crate::application::{config, state::AppState};
use crate::infrastructure::database::Database;

pub async fn run() {
    let config = config::load();

    let db_pool = Database::connect(config.clone().into())
        .await
        .expect("Failed to connect to the database");

    Database::migrate(&db_pool)
        .await
        .expect("Failed to run the migration");

    let shared_state = Arc::new(AppState {
        config,
        db_pool
    });

    server::start(shared_state).await;
}