#[derive(Debug, Clone)]
pub struct PostgresOptions {
    pub db: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub passsord: String,

    // connection pool
    pub max_connections: u32
}

impl PostgresOptions {
    pub fn connection_url(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.user, self.passsord, self.host, self.port, self.db
        )
    }

    pub fn set_db(&mut self, postgres_db: &str) {
        self.db = postgres_db.to_owned();
    }

    pub fn db(&self) -> String {
        self.db.clone()
    }

    pub fn set_max_connections(&mut self, max_connections: u32) {
        self.max_connections = max_connections;
    }

    pub fn max_connections(&self) -> u32 {
        self.max_connections
    }
}