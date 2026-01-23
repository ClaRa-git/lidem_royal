use sqlx::{FromRow, MySql, Pool};
use std::sync::Arc;

/// Connection pool partagé (thread-safe)
pub type DbPool = Arc<Pool<MySql>>;

/// URL de connexion à la base de données MariaDB
pub fn get_database_url() -> String {
    std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "mysql://lidem_user:lidem_password@localhost:3306/lidem_game".to_string()
    })
}

/// Initialise la base de données serveur et retourne un pool de connexions
pub async fn init_database() -> Result<DbPool, sqlx::Error> {
    let database_url = get_database_url();
    let pool = Pool::connect(&database_url).await?;

    // Créer les tables si elles n'existent pas (normalement créées par init.sql)
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id BIGINT AUTO_INCREMENT PRIMARY KEY,
            username VARCHAR(255) NOT NULL UNIQUE,
            password_hash VARCHAR(255) NOT NULL,
            icon_url VARCHAR(500),
            trophies INT DEFAULT 0,
            best_trophies INT DEFAULT 0,
            level INT DEFAULT 1,
            cooks INT DEFAULT 0,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            INDEX idx_username (username)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sessions (
            token VARCHAR(255) PRIMARY KEY,
            user_id BIGINT NOT NULL,
            username VARCHAR(255) NOT NULL,
            expires_at TIMESTAMP NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
            INDEX idx_user_id (user_id),
            INDEX idx_expires_at (expires_at)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci",
    )
    .execute(&pool)
    .await?;

    Ok(Arc::new(pool))
}

#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    #[allow(dead_code)]
    pub icon_url: Option<String>,
    #[allow(dead_code)]
    pub trophies: i32,
    #[allow(dead_code)]
    pub best_trophies: i32,
    #[allow(dead_code)]
    pub level: i32,
    #[allow(dead_code)]
    pub cooks: i32,
}

/// Crée un nouvel utilisateur
pub async fn create_user(
    pool: &DbPool,
    username: &str,
    password_hash: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query("INSERT INTO users (username, password_hash) VALUES (?, ?)")
        .bind(username)
        .bind(password_hash)
        .execute(pool.as_ref())
        .await?;

    Ok(result.last_insert_id() as i64)
}

/// Récupère un utilisateur par username
pub async fn get_user_by_username(
    pool: &DbPool,
    username: &str,
) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, icon_url, trophies, best_trophies, level, cooks
         FROM users WHERE username = ?",
    )
    .bind(username)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(user)
}

/// Crée une nouvelle session
pub async fn create_session(
    pool: &DbPool,
    user_id: i64,
    username: &str,
) -> Result<String, sqlx::Error> {
    let token = uuid::Uuid::new_v4().to_string();
    let expires_at = chrono::Utc::now() + chrono::Duration::days(30);

    sqlx::query("INSERT INTO sessions (token, user_id, username, expires_at) VALUES (?, ?, ?, ?)")
        .bind(&token)
        .bind(user_id)
        .bind(username)
        .bind(expires_at)
        .execute(pool.as_ref())
        .await?;

    Ok(token)
}

#[derive(Debug, FromRow)]
struct SessionRow {
    username: String,
    expires_at: chrono::DateTime<chrono::Utc>,
}

/// Vérifie une session et retourne le username si valide
pub async fn verify_session(pool: &DbPool, token: &str) -> Result<Option<String>, sqlx::Error> {
    let row = sqlx::query_as::<_, SessionRow>(
        "SELECT username, expires_at FROM sessions WHERE token = ?",
    )
    .bind(token)
    .fetch_optional(pool.as_ref())
    .await?;

    if let Some(session) = row {
        // Vérifier si la session n'est pas expirée
        if session.expires_at > chrono::Utc::now() {
            return Ok(Some(session.username));
        }
    }

    Ok(None)
}

/// Supprime une session (logout)
#[allow(dead_code)]
pub async fn delete_session(pool: &DbPool, token: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE token = ?")
        .bind(token)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}
