use axum::{
    Router,
    routing::get
};

use crate::{application::state::SharedState, handlers::user_handlers::list_users_handler};

pub fn routes() -> Router<SharedState> {
    Router::new()
        .route("/",get(list_users_handler))
}