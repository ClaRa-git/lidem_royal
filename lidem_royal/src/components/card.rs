use bevy::prelude::*;

/// Component marker for a card in the deck/battle
#[derive(Component)]
pub struct DeckCard {
    pub id: usize,
}

/// Component for a card displayed in collections/UI
/// Contains only the card_id - data is fetched from GameData cache
#[derive(Component, Clone)]
pub struct CardComponent {
    /// The ID of the card in the database
    pub card_id: i64,
    /// Whether this card is owned by the user
    pub is_owned: bool,
}

impl CardComponent {
    /// Create a new CardComponent with the given card ID
    pub fn new(card_id: i64, is_owned: bool) -> Self {
        Self { card_id, is_owned }
    }

    /// Create a card component for an owned card
    pub fn owned(card_id: i64) -> Self {
        Self::new(card_id, true)
    }

    /// Create a card component for an unowned card
    pub fn unowned(card_id: i64) -> Self {
        Self::new(card_id, false)
    }
}

/// Marker component for the card name text
#[derive(Component)]
pub struct CardNameText;

/// Marker component for the card cost text
#[derive(Component)]
pub struct CardCostText;

/// Marker component for the card image
#[derive(Component)]
pub struct CardImage;