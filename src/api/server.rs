use std::sync::Arc;

use axum::{
    response::IntoResponse, routing::{any, get}, Json, Router
};
use serde_json::json;
use tokio::net::TcpListener;

use crate::{api::{error::ApiError, routes::user_routes}, application::state::SharedState};

pub async fn start(state: SharedState) {
    let router = Router::new()
        .route("/", get(root_handler))
        .nest("/users", user_routes::routes())
        .with_state(Arc::clone(&state));

    let addr = state.config.service_socket_address();
    let listneer = TcpListener::bind(addr).await.unwrap();

    axum::serve(listneer, router)
        .await
        .unwrap();
    
}

pub async fn root_handler() -> Result<impl IntoResponse, ApiError> {
    Ok(Json(json!({"message": "hello from exum"})))
}