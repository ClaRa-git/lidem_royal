use sqlx::FromRow;
use crate::database::DbPool;

/// Card model
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct Card {
    pub id: i64,
    pub label: String,
    pub max_level: i32,
    pub range: Option<f32>,
    pub damage: Option<i32>,
    pub health: Option<i32>,
    pub level: i32,
    pub movement_speed: Option<f32>,
    pub attack_speed: Option<f32>,
    pub elixir_cost: i32,
    pub life_time: Option<f32>,
    pub radius: Option<f32>,
    #[serde(rename = "type")]
    pub card_type: String,
    pub rarity: String,
    pub icon_path: Option<String>,
}

/// User's card (with quantity)
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct UserCard {
    pub card_id: i64,
    pub label: String,
    pub quantity: i32,
    pub level: i32,
    pub max_level: i32,
    pub elixir_cost: i32,
    pub card_type: String,
    pub rarity: String,
    pub icon_path: Option<String>,
}

/// Get all cards
pub async fn get_all_cards(pool: &DbPool) -> Result<Vec<Card>, sqlx::Error> {
    let cards = sqlx::query_as::<_, Card>(
        "SELECT id, label, max_level, 
                CAST(`range` AS DOUBLE) as `range`, 
                damage, health, level,
                CAST(movement_speed AS DOUBLE) as movement_speed, 
                CAST(attack_speed AS DOUBLE) as attack_speed, 
                elixir_cost, 
                CAST(life_time AS DOUBLE) as life_time, 
                CAST(radius AS DOUBLE) as radius,
                type as card_type, rarity, icon_path
         FROM cards
         ORDER BY elixir_cost, label"
    )
    .fetch_all(pool.as_ref())
    .await?;

    Ok(cards)
}

/// Get card by ID
pub async fn get_card_by_id(pool: &DbPool, card_id: i64) -> Result<Option<Card>, sqlx::Error> {
    let card = sqlx::query_as::<_, Card>(
        "SELECT id, label, max_level, 
                CAST(`range` AS DOUBLE) as `range`, 
                damage, health, level,
                CAST(movement_speed AS DOUBLE) as movement_speed, 
                CAST(attack_speed AS DOUBLE) as attack_speed, 
                elixir_cost, 
                CAST(life_time AS DOUBLE) as life_time, 
                CAST(radius AS DOUBLE) as radius,
                type as card_type, rarity, icon_path
         FROM cards
         WHERE id = ?"
    )
    .bind(card_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(card)
}

/// Get cards by type
pub async fn get_cards_by_type(
    pool: &DbPool,
    card_type: &str,
) -> Result<Vec<Card>, sqlx::Error> {
    let cards = sqlx::query_as::<_, Card>(
        "SELECT id, label, max_level, `range`, damage, health, level,
                movement_speed, attack_speed, elixir_cost, life_time, radius,
                type as card_type, rarity, icon_path
         FROM cards
         WHERE type = ?
         ORDER BY elixir_cost, label"
    )
    .bind(card_type)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(cards)
}

/// Get cards by rarity
pub async fn get_cards_by_rarity(
    pool: &DbPool,
    rarity: &str,
) -> Result<Vec<Card>, sqlx::Error> {
    let cards = sqlx::query_as::<_, Card>(
        "SELECT id, label, max_level, `range`, damage, health, level,
                movement_speed, attack_speed, elixir_cost, life_time, radius,
                type as card_type, rarity, icon_path
         FROM cards
         WHERE rarity = ?
         ORDER BY elixir_cost, label"
    )
    .bind(rarity)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(cards)
}

/// Get user's card collection
pub async fn get_user_cards(pool: &DbPool, user_id: i64) -> Result<Vec<UserCard>, sqlx::Error> {
    let cards = sqlx::query_as::<_, UserCard>(
        "SELECT c.id as card_id, c.label, uc.quantity, uc.level,
                c.max_level, c.elixir_cost, c.type as card_type,
                c.rarity, c.icon_path
         FROM user_cards uc
         INNER JOIN cards c ON uc.card_id = c.id
         WHERE uc.user_id = ?
         ORDER BY c.elixir_cost, c.label"
    )
    .bind(user_id)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(cards)
}

/// Give a card to a user (or add quantity if they already have it)
pub async fn give_card_to_user(
    pool: &DbPool,
    user_id: i64,
    card_id: i64,
    quantity: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO user_cards (user_id, card_id, quantity)
         VALUES (?, ?, ?)
         ON DUPLICATE KEY UPDATE quantity = quantity + VALUES(quantity)"
    )
    .bind(user_id)
    .bind(card_id)
    .bind(quantity)
    .execute(pool.as_ref())
    .await?;

    Ok(())
}

/// Upgrade a user's card level
pub async fn upgrade_card(
    pool: &DbPool,
    user_id: i64,
    card_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE user_cards
         SET level = level + 1
         WHERE user_id = ? AND card_id = ?"
    )
    .bind(user_id)
    .bind(card_id)
    .execute(pool.as_ref())
    .await?;

    Ok(())
}

/// Check if user has a specific card
pub async fn user_has_card(
    pool: &DbPool,
    user_id: i64,
    card_id: i64,
) -> Result<bool, sqlx::Error> {
    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM user_cards WHERE user_id = ? AND card_id = ?"
    )
    .bind(user_id)
    .bind(card_id)
    .fetch_one(pool.as_ref())
    .await?;

    Ok(count > 0)
}

/// Get IDs of all cards owned by user
pub async fn get_user_card_ids(pool: &DbPool, user_id: i64) -> Result<Vec<i64>, sqlx::Error> {
    let card_ids = sqlx::query_scalar::<_, i64>(
        "SELECT card_id FROM user_cards WHERE user_id = ?"
    )
    .bind(user_id)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(card_ids)
}
