use sqlx::FromRow;
use crate::database::DbPool;

/// User audio settings model
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct UserSettings {
    pub user_id: i64,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

/// Default settings values
const DEFAULT_MUSIC_VOLUME: f32 = 0.5;
const DEFAULT_SFX_VOLUME: f32 = 0.5;

/// Get user settings, returns default values if not found
pub async fn get_user_settings(
    pool: &DbPool,
    user_id: i64,
) -> Result<UserSettings, sqlx::Error> {
    let settings = sqlx::query_as::<_, UserSettings>(
        "SELECT user_id, music_volume, sfx_volume FROM user_settings WHERE user_id = ?"
    )
    .bind(user_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(settings.unwrap_or(UserSettings {
        user_id,
        music_volume: DEFAULT_MUSIC_VOLUME,
        sfx_volume: DEFAULT_SFX_VOLUME,
    }))
}

/// Update or insert user settings (upsert)
pub async fn update_user_settings(
    pool: &DbPool,
    user_id: i64,
    music_volume: f32,
    sfx_volume: f32,
) -> Result<(), sqlx::Error> {
    // Clamp values between 0.0 and 1.0
    let music_volume = music_volume.clamp(0.0, 1.0);
    let sfx_volume = sfx_volume.clamp(0.0, 1.0);

    sqlx::query(
        "INSERT INTO user_settings (user_id, music_volume, sfx_volume)
         VALUES (?, ?, ?)
         ON DUPLICATE KEY UPDATE music_volume = VALUES(music_volume), sfx_volume = VALUES(sfx_volume)"
    )
    .bind(user_id)
    .bind(music_volume)
    .bind(sfx_volume)
    .execute(pool.as_ref())
    .await?;

    Ok(())
}
