use sqlx::FromRow;
use crate::database::DbPool;

/// Deck model
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct Deck {
    pub id: i64,
    pub user_id: i64,
    pub label: String,
    pub is_active: bool,
}

/// Deck with cards
#[derive(Debug, Clone, serde::Serialize)]
pub struct DeckWithCards {
    pub id: i64,
    pub label: String,
    pub is_active: bool,
    pub cards: Vec<DeckCard>,
}

/// Card in a deck (with position)
#[derive(Debug, Clone, FromRow, serde::Serialize)]
pub struct DeckCard {
    pub card_id: i64,
    pub label: String,
    pub elixir_cost: i32,
    pub icon_path: Option<String>,
    pub position: i32,
}

/// Get all decks for a user
pub async fn get_user_decks(pool: &DbPool, user_id: i64) -> Result<Vec<Deck>, sqlx::Error> {
    let decks = sqlx::query_as::<_, Deck>(
        "SELECT id, user_id, label, is_active
         FROM decks
         WHERE user_id = ?
         ORDER BY is_active DESC, label",
    )
    .bind(user_id)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(decks)
}

/// Get a specific deck by ID
pub async fn get_deck_by_id(
    pool: &DbPool,
    deck_id: i64,
    user_id: i64,
) -> Result<Option<Deck>, sqlx::Error> {
    let deck = sqlx::query_as::<_, Deck>(
        "SELECT id, user_id, label, is_active
         FROM decks
         WHERE id = ? AND user_id = ?",
    )
    .bind(deck_id)
    .bind(user_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(deck)
}

/// Get user's active deck
pub async fn get_active_deck(pool: &DbPool, user_id: i64) -> Result<Option<Deck>, sqlx::Error> {
    let deck = sqlx::query_as::<_, Deck>(
        "SELECT id, user_id, label, is_active
         FROM decks
         WHERE user_id = ? AND is_active = TRUE
         LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool.as_ref())
    .await?;

    Ok(deck)
}

/// Get deck with all its cards
pub async fn get_deck_with_cards(
    pool: &DbPool,
    deck_id: i64,
    user_id: i64,
) -> Result<Option<DeckWithCards>, sqlx::Error> {
    // First get the deck
    let deck = match get_deck_by_id(pool, deck_id, user_id).await? {
        Some(d) => d,
        None => return Ok(None),
    };

    // Then get the cards
    let cards = sqlx::query_as::<_, DeckCard>(
        "SELECT c.id as card_id, c.label, c.elixir_cost, c.icon_path, dc.position
         FROM deck_cards dc
         INNER JOIN cards c ON dc.card_id = c.id
         WHERE dc.deck_id = ?
         ORDER BY dc.position",
    )
    .bind(deck_id)
    .fetch_all(pool.as_ref())
    .await?;

    Ok(Some(DeckWithCards {
        id: deck.id,
        label: deck.label,
        is_active: deck.is_active,
        cards,
    }))
}

/// Create a new deck for a user
pub async fn create_deck(
    pool: &DbPool,
    user_id: i64,
    label: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query("INSERT INTO decks (user_id, label) VALUES (?, ?)")
        .bind(user_id)
        .bind(label)
        .execute(pool.as_ref())
        .await?;

    Ok(result.last_insert_id() as i64)
}

/// Set a deck as active (and deactivate others)
pub async fn set_active_deck(
    pool: &DbPool,
    deck_id: i64,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    // First deactivate all user's decks
    sqlx::query("UPDATE decks SET is_active = FALSE WHERE user_id = ?")
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    // Then activate the selected deck
    sqlx::query("UPDATE decks SET is_active = TRUE WHERE id = ? AND user_id = ?")
        .bind(deck_id)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Add a card to a deck at a specific position (1-6)
pub async fn add_card_to_deck(
    pool: &DbPool,
    deck_id: i64,
    card_id: i64,
    position: i32,
) -> Result<(), sqlx::Error> {
    // Validate position
    if !(1..=6).contains(&position) {
        return Err(sqlx::Error::Protocol("Position must be between 1 and 6".into()));
    }

    sqlx::query(
        "INSERT INTO deck_cards (deck_id, card_id, position)
         VALUES (?, ?, ?)
         ON DUPLICATE KEY UPDATE card_id = VALUES(card_id)",
    )
    .bind(deck_id)
    .bind(card_id)
    .bind(position)
    .execute(pool.as_ref())
    .await?;

    Ok(())
}

/// Remove a card from a deck
pub async fn remove_card_from_deck(
    pool: &DbPool,
    deck_id: i64,
    card_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM deck_cards WHERE deck_id = ? AND card_id = ?")
        .bind(deck_id)
        .bind(card_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Delete a deck
pub async fn delete_deck(
    pool: &DbPool,
    deck_id: i64,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM decks WHERE id = ? AND user_id = ?")
        .bind(deck_id)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Rename a deck
pub async fn rename_deck(
    pool: &DbPool,
    deck_id: i64,
    user_id: i64,
    new_label: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE decks SET label = ? WHERE id = ? AND user_id = ?")
        .bind(new_label)
        .bind(deck_id)
        .bind(user_id)
        .execute(pool.as_ref())
        .await?;

    Ok(())
}

/// Count cards in a deck
pub async fn count_deck_cards(pool: &DbPool, deck_id: i64) -> Result<i64, sqlx::Error> {
    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM deck_cards WHERE deck_id = ?")
        .bind(deck_id)
        .fetch_one(pool.as_ref())
        .await?;

    Ok(count)
}
