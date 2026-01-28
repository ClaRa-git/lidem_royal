use bevy::prelude::*;
use bevy::time::{Timer, TimerMode};

#[derive(Component)]
pub struct DeckCard {
    pub id: usize,
    pub cooldown:  Option<Timer>,
    pub cooldown_ui: Option<Entity>, // new: overlay node for cooldown
}

impl DeckCard {
    /// Create a new DeckCard
    pub fn new(id: usize) -> Self {
        DeckCard {
            id,
            cooldown: None,
            cooldown_ui: None,
        }
    }

    /// Start the cooldown for this card
    pub fn start_cooldown(&mut self, duration: f32) {
        self.cooldown = Some(Timer::from_seconds(duration, TimerMode::Once));
    }

    /// Check if the cooldown has finished
    pub fn is_ready(&self) -> bool {
        self.cooldown.as_ref().map_or(true, |t| t.finished())
    }
}