use sqlx::FromRow;
use crate::database::DbPool;

#[derive(Debug, FromRow)]
struct SessionRow {
    user_id: i64,
    username: String,
    expires_at: chrono::DateTime<chrono::Utc>,
}

/// Session data returned from verification
#[derive(Debug, Clone)]
pub struct SessionData {
    pub user_id: i64,
    pub username: String,
}

/// Create a new session for a user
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

/// Verify a session token and return the session data if valid
pub async fn verify_session(pool: &DbPool, token: &str) -> Result<Option<SessionData>, sqlx::Error> {
    let row = sqlx::query_as::<_, SessionRow>(
        "SELECT user_id, username, expires_at FROM sessions WHERE token = ?",
    )
    .bind(token)
    .fetch_optional(pool.as_ref())
    .await?;

    if let Some(session) = row {
        // Check if session is not expired
        if session.expires_at > chrono::Utc::now() {
            return Ok(Some(SessionData {
                user_id: session.user_id,
                username: session.username,
            }));
        }
    }

    Ok(None)
}

/// Delete a session (logout)
pub async fn delete_session(pool: &DbPool, token: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE token = ?")
        .bind(token)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Delete all expired sessions (cleanup)
pub async fn delete_expired_sessions(pool: &DbPool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM sessions WHERE expires_at < NOW()")
        .execute(pool.as_ref())
        .await?;

    Ok(result.rows_affected())
}

/// Delete all sessions for a user (force logout)
pub async fn delete_user_sessions(pool: &DbPool, user_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Update the username in a session (after username change)
pub async fn update_session_username(pool: &DbPool, token: &str, new_username: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sessions SET username = ? WHERE token = ?")
        .bind(new_username)
        .bind(token)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}
