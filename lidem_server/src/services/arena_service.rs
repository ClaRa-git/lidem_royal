use sqlx::FromRow;
use crate::database::DbPool;

/// Arena model
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct Arena {
    pub id: i64,
    pub name: String,
    pub required_trophies: i32,
    pub icon_path: Option<String>,
}

/// Get all arenas
pub async fn get_all_arenas(pool: &DbPool) -> Result<Vec<Arena>, sqlx::Error> {
    let arenas = sqlx::query_as::<_, Arena>(
        "SELECT id, name, required_trophies, icon_path
         FROM arenas
         ORDER BY required_trophies"
    )
    .fetch_all(pool.as_ref())
    .await?;

    Ok(arenas)
}

/// Get arena by ID
pub async fn get_arena_by_id(pool: &DbPool, arena_id: i64) -> Result<Option<Arena>, sqlx::Error> {
    let arena = sqlx::query_as::<_, Arena>(
        "SELECT id, name, required_trophies, icon_path
         FROM arenas
         WHERE id = ?"
    )
    .bind(arena_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(arena)
}

/// Get arena for a specific trophy count (highest arena the player qualifies for)
pub async fn get_arena_for_trophies(
    pool: &DbPool,
    trophies: i32,
) -> Result<Option<Arena>, sqlx::Error> {
    let arena = sqlx::query_as::<_, Arena>(
        "SELECT id, name, required_trophies, icon_path
         FROM arenas
         WHERE required_trophies <= ?
         ORDER BY required_trophies DESC
         LIMIT 1"
    )
    .bind(trophies)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(arena)
}
