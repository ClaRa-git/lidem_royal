use sqlx::FromRow;
use crate::database::DbPool;

/// Game status enum
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum GameStatus {
    Pending,
    InProgress,
    Completed,
    Abandoned,
}

impl GameStatus {
    pub fn as_str(&self) -> &str {
        match self {
            GameStatus::Pending => "pending",
            GameStatus::InProgress => "in_progress",
            GameStatus::Completed => "completed",
            GameStatus::Abandoned => "abandoned",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(GameStatus::Pending),
            "in_progress" => Some(GameStatus::InProgress),
            "completed" => Some(GameStatus::Completed),
            "abandoned" => Some(GameStatus::Abandoned),
            _ => None,
        }
    }
}

/// Game model
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct Game {
    pub id: i64,
    pub user_id: i64,
    pub opponent_id: Option<i64>,
    pub arena_id: i64,
    pub user_deck_id: Option<i64>,
    pub opponent_deck_id: Option<i64>,
    pub status: String,
    pub winner_id: Option<i64>,
    pub user_crowns: i8,
    pub opponent_crowns: i8,
    pub user_trophies_change: i32,
    pub opponent_trophies_change: i32,
    pub duration_seconds: Option<i32>,
    pub replay_data: Option<String>,
    #[sqlx(default)]
    pub created_at: Option<sqlx::types::chrono::NaiveDateTime>,
    #[sqlx(default)]
    pub updated_at: Option<sqlx::types::chrono::NaiveDateTime>,
}

/// Create a new game
pub async fn create_game(
    pool: &DbPool,
    user_id: i64,
    opponent_id: Option<i64>,
    arena_id: i64,
    user_deck_id: Option<i64>,
    opponent_deck_id: Option<i64>,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO games (user_id, opponent_id, arena_id, user_deck_id, opponent_deck_id, status)
         VALUES (?, ?, ?, ?, ?, 'pending')"
    )
    .bind(user_id)
    .bind(opponent_id)
    .bind(arena_id)
    .bind(user_deck_id)
    .bind(opponent_deck_id)
    .execute(pool.as_ref())
    .await?;

    Ok(result.last_insert_id() as i64)
}

/// Get game by ID
pub async fn get_game_by_id(
    pool: &DbPool,
    game_id: i64,
) -> Result<Option<Game>, sqlx::Error> {
    let game = sqlx::query_as::<_, Game>(
        "SELECT id, user_id, opponent_id, arena_id, user_deck_id, opponent_deck_id,
                status, winner_id, user_crowns, opponent_crowns,
                user_trophies_change, opponent_trophies_change,
                duration_seconds, replay_data, created_at, updated_at
         FROM games
         WHERE id = ?"
    )
    .bind(game_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(game)
}

/// Get all games for a user (with pagination)
pub async fn get_user_games(
    pool: &DbPool,
    user_id: i64,
    limit: i64,
    offset: i64,
) -> Result<Vec<Game>, sqlx::Error> {
    let games = sqlx::query_as::<_, Game>(
        "SELECT id, user_id, opponent_id, arena_id, user_deck_id, opponent_deck_id,
                status, winner_id, user_crowns, opponent_crowns,
                user_trophies_change, opponent_trophies_change,
                duration_seconds, replay_data, created_at, updated_at
         FROM games
         WHERE user_id = ? OR opponent_id = ?
         ORDER BY created_at DESC
         LIMIT ? OFFSET ?"
    )
    .bind(user_id)
    .bind(user_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(games)
}

/// Get recent games for a user
pub async fn get_recent_games(
    pool: &DbPool,
    user_id: i64,
    limit: i64,
) -> Result<Vec<Game>, sqlx::Error> {
    get_user_games(pool, user_id, limit, 0).await
}

/// Update game status
pub async fn update_game_status(
    pool: &DbPool,
    game_id: i64,
    status: GameStatus,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE games SET status = ? WHERE id = ?"
    )
    .bind(status.as_str())
    .bind(game_id)
    .execute(pool.as_ref())
    .await?;

    Ok(())
}

/// Start a game (set status to in_progress)
pub async fn start_game(
    pool: &DbPool,
    game_id: i64,
) -> Result<(), sqlx::Error> {
    update_game_status(pool, game_id, GameStatus::InProgress).await
}

/// Complete a game with results
pub async fn complete_game(
    pool: &DbPool,
    game_id: i64,
    winner_id: Option<i64>,
    user_crowns: i8,
    opponent_crowns: i8,
    user_trophies_change: i32,
    opponent_trophies_change: i32,
    duration_seconds: i32,
    replay_data: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE games
         SET status = 'completed',
             winner_id = ?,
             user_crowns = ?,
             opponent_crowns = ?,
             user_trophies_change = ?,
             opponent_trophies_change = ?,
             duration_seconds = ?,
             replay_data = ?
         WHERE id = ?"
    )
    .bind(winner_id)
    .bind(user_crowns)
    .bind(opponent_crowns)
    .bind(user_trophies_change)
    .bind(opponent_trophies_change)
    .bind(duration_seconds)
    .bind(replay_data)
    .bind(game_id)
    .execute(pool.as_ref())
    .await?;

    Ok(())
}

/// Abandon a game
pub async fn abandon_game(
    pool: &DbPool,
    game_id: i64,
) -> Result<(), sqlx::Error> {
    update_game_status(pool, game_id, GameStatus::Abandoned).await
}

/// Get active game for a user (if any)
pub async fn get_active_game(
    pool: &DbPool,
    user_id: i64,
) -> Result<Option<Game>, sqlx::Error> {
    let game = sqlx::query_as::<_, Game>(
        "SELECT id, user_id, opponent_id, arena_id, user_deck_id, opponent_deck_id,
                status, winner_id, user_crowns, opponent_crowns,
                user_trophies_change, opponent_trophies_change,
                duration_seconds, replay_data, created_at, updated_at
         FROM games
         WHERE (user_id = ? OR opponent_id = ?)
           AND status IN ('pending', 'in_progress')
         ORDER BY created_at DESC
         LIMIT 1"
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(game)
}

/// Get game statistics for a user
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct GameStats {
    pub total_games: i64,
    pub wins: i64,
    pub losses: i64,
    pub draws: i64,
}

pub async fn get_user_stats(
    pool: &DbPool,
    user_id: i64,
) -> Result<GameStats, sqlx::Error> {
    let stats = sqlx::query_as::<_, GameStats>(
        "SELECT
            COUNT(*) as total_games,
            SUM(CASE WHEN winner_id = ? THEN 1 ELSE 0 END) as wins,
            SUM(CASE WHEN winner_id IS NOT NULL AND winner_id != ? THEN 1 ELSE 0 END) as losses,
            SUM(CASE WHEN winner_id IS NULL AND status = 'completed' THEN 1 ELSE 0 END) as draws
         FROM games
         WHERE (user_id = ? OR opponent_id = ?)
           AND status = 'completed'"
    )
    .bind(user_id)
    .bind(user_id)
    .bind(user_id)
    .bind(user_id)
    .fetch_one(pool.as_ref())
    .await?;

    Ok(stats)
}
