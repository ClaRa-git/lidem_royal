use sqlx::{MySql, Pool};
use std::sync::Arc;

/// Shared database connection pool (thread-safe)
pub type DbPool = Arc<Pool<MySql>>;

/// Get database URL from environment or use default
pub fn get_database_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "mysql://lidem_user:lidem_password@localhost:3306/lidem_game".to_string()
    })
}

/// Initialize database connection pool
/// Note: Table creation is handled by docker/init.sql
pub async fn init_database() -> Result<DbPool, sqlx::Error> {
    let database_url = get_database_url();
    let pool = Pool::connect(&database_url).await?;

    Ok(Arc::new(pool))
}
