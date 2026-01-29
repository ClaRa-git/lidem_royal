use bevy::prelude::*;
use crate::client::network::Card;

/// Resource qui contient toutes les cartes chargées depuis la BDD
#[derive(Resource, Default, Clone)]
pub struct GameCards {
    pub cards: Vec<Card>,
    pub loaded: bool,
}

impl GameCards {
    pub fn new() -> Self {
        Self {
            cards: Vec::new(),
            loaded: false,
        }
    }

    /// Récupère une carte par son label
    pub fn get_by_label(&self, label: &str) -> Option<&Card> {
        self.cards.iter().find(|c| c.label.to_lowercase() == label.to_lowercase())
    }

    /// Récupère une carte par son ID
    pub fn get_by_id(&self, id: i64) -> Option<&Card> {
        self.cards.iter().find(|c| c.id == id)
    }

    /// Récupère toutes les cartes de type "Troop" ou "Combattant"
    pub fn get_troops(&self) -> Vec<&Card> {
        self.cards.iter()
            .filter(|c| c.card_type == "Troop" || c.card_type == "Combattant")
            .collect()
    }
}
