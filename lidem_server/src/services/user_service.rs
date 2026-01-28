use sqlx::FromRow;
use crate::database::DbPool;

/// User model
#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub icon_url: Option<String>,
    pub trophies: i32,
    pub best_trophies: i32,
    pub level: i32,
    pub cooks: i32,
}

/// User profile (public info without password hash)
#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct UserProfile {
    pub id: i64,
    pub username: String,
    pub icon_url: Option<String>,
    pub trophies: i32,
    pub best_trophies: i32,
    pub level: i32,
    pub cooks: i32,
}

/// Default avatar for new users
const DEFAULT_AVATAR_URL: &str = "/download_avatar/soldat.png";

/// Create a new user
pub async fn create_user(
    pool: &DbPool,
    username: &str,
    password_hash: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, icon_url) VALUES (?, ?, ?)"
    )
    .bind(username)
    .bind(password_hash)
    .bind(DEFAULT_AVATAR_URL)
    .execute(pool.as_ref())
    .await?;

    Ok(result.last_insert_id() as i64)
}

/// Get user by username
pub async fn get_user_by_username(
    pool: &DbPool,
    username: &str,
) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, icon_url, trophies, best_trophies, level, cooks
         FROM users
         WHERE username = ?"
    )
    .bind(username)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(user)
}

/// Get user by ID
pub async fn get_user_by_id(
    pool: &DbPool,
    user_id: i64,
) -> Result<Option<User>, sqlx::Error> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, icon_url, trophies, best_trophies, level, cooks
         FROM users
         WHERE id = ?"
    )
    .bind(user_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(user)
}

/// Get user profile (without password hash)
pub async fn get_user_profile(
    pool: &DbPool,
    user_id: i64,
) -> Result<Option<UserProfile>, sqlx::Error> {
    let profile = sqlx::query_as::<_, UserProfile>(
        "SELECT id, username, icon_url, trophies, best_trophies, level, cooks
         FROM users
         WHERE id = ?"
    )
    .bind(user_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(profile)
}

/// Update user trophies (and best_trophies if higher)
pub async fn update_trophies(
    pool: &DbPool,
    user_id: i64,
    new_trophies: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE users
         SET trophies = ?,
             best_trophies = GREATEST(best_trophies, ?)
         WHERE id = ?"
    )
    .bind(new_trophies)
    .bind(new_trophies)
    .bind(user_id)
    .execute(pool.as_ref())
    .await?;

    Ok(())
}

/// Update user level
pub async fn update_level(
    pool: &DbPool,
    user_id: i64,
    new_level: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET level = ? WHERE id = ?")
        .bind(new_level)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

pub async fn set_cooks(
    pool: &DbPool,
    user_id: i64,
    amount: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET cooks = ? WHERE id = ?")
        .bind(amount)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;
    Ok(())
}

/// Update user currency (cooks)
pub async fn update_cooks(
    pool: &DbPool,
    user_id: i64,
    amount: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET cooks = cooks + ? WHERE id = ?")
        .bind(amount)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Update user icon
pub async fn update_icon(
    pool: &DbPool,
    user_id: i64,
    icon_url: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET icon_url = ? WHERE id = ?")
        .bind(icon_url)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Update user password hash
pub async fn update_password(
    pool: &DbPool,
    user_id: i64,
    password_hash: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(password_hash)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(result.rows_affected() > 0)
}

/// Update user username
pub async fn update_username(
    pool: &DbPool,
    user_id: i64,
    new_username: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("UPDATE users SET username = ? WHERE id = ?")
        .bind(new_username)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(result.rows_affected() > 0)
}
