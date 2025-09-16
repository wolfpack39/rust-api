use axum::extract::State;
use axum::Json;
use sqlx::query_as;

use crate::application::state::SharedState;
use crate::models::user::User;
use crate::{
    api::ApiError
};

pub async fn list_users_handler(
    State(state): State<SharedState>
) -> Result<Json<Vec<User>>, ApiError> {
    
    let users = query_as::<_, User>("SELECT * FROM USERS")
        .fetch_all(&state.db_pool)
        .await?;

    Ok(Json(users))
}