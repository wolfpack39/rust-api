use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::infrastructure::database::{DatabaseError, DatabaseOptions};

#[non_exhaustive]
pub struct PostgresDatabase {
    pool: PgPool,
    options: DatabaseOptions
}

impl PostgresDatabase {
    pub async fn connect(options: DatabaseOptions) -> Result<Self, DatabaseError> {
        let connection_url = options.postgres.connection_url();
        let max_connections = options.postgres.max_connections();

        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .connect(&connection_url)
            .await?;

        Ok(Self { pool, options })
    }

    pub const fn pool(&self) -> &PgPool {
        &self.pool
    }
}