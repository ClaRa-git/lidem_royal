use bevy::prelude::*;
use bevy::time::{Timer, TimerMode};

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
}

#[derive(Component, Debug)]
pub struct DeckCard {
    pub id: usize,
    pub cooldown: Option<Timer>,
    pub cooldown_ui: Option<Entity>, // overlay entity
    pub blocked_until_elixir: Option<f32>,
}

impl Clone for DeckCard {
    fn clone(&self) -> Self {
        DeckCard {
            id: self.id,
            cooldown: None,
            cooldown_ui: None,
            blocked_until_elixir: None,
        }
    }
}

impl DeckCard {
    pub fn new(id: usize) -> Self {
        DeckCard {
            id,
            cooldown: None,
            cooldown_ui: None,
            blocked_until_elixir: None,
        }
    }

    pub fn start_cooldown(&mut self, seconds: f32) {
        self.cooldown = Some(Timer::from_seconds(seconds, TimerMode::Once));
    }

    pub fn is_ready(&self) -> bool {
        self.cooldown.as_ref().map_or(true, |t| t.finished())
    }
}
