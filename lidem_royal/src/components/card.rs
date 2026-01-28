use bevy::prelude::*;
use bevy::time::{Timer, TimerMode};

#[derive(Component)]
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
