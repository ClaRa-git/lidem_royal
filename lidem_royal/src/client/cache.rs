use std::collections::{HashMap, HashSet};
use super::network::{Card, Arena, fetch_all_cards, fetch_all_arenas, fetch_user_card_ids};

/// Game data cache - stores static data loaded at startup
#[derive(Debug, Default)]
pub struct GameCache {
    /// All cards indexed by ID for fast lookup
    cards_by_id: HashMap<i64, Card>,
    /// All cards as a list
    cards: Vec<Card>,
    /// All arenas indexed by ID
    arenas_by_id: HashMap<i64, Arena>,
    /// All arenas as a list
    arenas: Vec<Arena>,
    /// IDs of cards owned by the user
    owned_card_ids: HashSet<i64>,
    /// Cache loaded flag
    is_loaded: bool,
}

impl GameCache {
    /// Create a new empty cache
    pub fn new() -> Self {
        Self::default()
    }

    /// Load all static game data from server
    pub async fn load(&mut self) -> Result<(), String> {
        println!("Loading game data from server...");

        // Fetch all cards
        let cards = fetch_all_cards().await?;
        println!("✓ Loaded {} cards", cards.len());

        // Fetch all arenas
        let arenas = fetch_all_arenas().await?;
        println!("✓ Loaded {} arenas", arenas.len());

        // Build card lookup maps
        self.cards_by_id = cards.iter().map(|c| (c.id, c.clone())).collect();
        self.cards = cards;

        // Build arena lookup maps
        self.arenas_by_id = arenas.iter().map(|a| (a.id, a.clone())).collect();
        self.arenas = arenas;

        self.is_loaded = true;
        println!("✓ Game cache loaded successfully");

        Ok(())
    }

    /// Check if cache is loaded
    pub fn is_loaded(&self) -> bool {
        self.is_loaded
    }

    /// Get all cards
    pub fn get_all_cards(&self) -> &Vec<Card> {
        &self.cards
    }

    /// Get card by ID (fast lookup)
    pub fn get_card(&self, id: i64) -> Option<&Card> {
        self.cards_by_id.get(&id)
    }

    /// Get cards by rarity
    pub fn get_cards_by_rarity(&self, rarity: &str) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|c| c.rarity == rarity)
            .collect()
    }

    /// Get cards by type
    pub fn get_cards_by_type(&self, card_type: &str) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|c| c.card_type == card_type)
            .collect()
    }

    /// Get all arenas
    pub fn get_all_arenas(&self) -> &Vec<Arena> {
        &self.arenas
    }

    /// Get arena by ID
    pub fn get_arena(&self, id: i64) -> Option<&Arena> {
        self.arenas_by_id.get(&id)
    }

    /// Get arena for a trophy count
    pub fn get_arena_for_trophies(&self, trophies: i32) -> Option<&Arena> {
        self.arenas
            .iter()
            .filter(|a| trophies >= a.required_trophies)
            .max_by_key(|a| a.required_trophies)
    }

    // ============================================================================
    // User Cards Methods
    // ============================================================================

    /// Load user's owned card IDs from server
    pub async fn load_user_cards(&mut self, token: &str) -> Result<(), String> {
        println!("Loading user cards from server...");

        let response = fetch_user_card_ids(token).await?;
        
        if !response.success {
            return Err(response.message.unwrap_or_else(|| "Erreur inconnue".to_string()));
        }

        self.owned_card_ids = response.owned_card_ids.into_iter().collect();
        println!("✓ Loaded {} owned cards", self.owned_card_ids.len());

        Ok(())
    }

    /// Check if user owns a specific card
    pub fn user_owns_card(&self, card_id: i64) -> bool {
        self.owned_card_ids.contains(&card_id)
    }

    /// Get IDs of cards owned by user
    pub fn get_owned_card_ids(&self) -> Vec<i64> {
        self.owned_card_ids.iter().copied().collect()
    }

    /// Get IDs of cards NOT owned by user
    pub fn get_unowned_card_ids(&self) -> Vec<i64> {
        self.cards
            .iter()
            .filter(|c| !self.owned_card_ids.contains(&c.id))
            .map(|c| c.id)
            .collect()
    }

    /// Get all owned cards (full data)
    pub fn get_owned_cards(&self) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|c| self.owned_card_ids.contains(&c.id))
            .collect()
    }

    /// Get all unowned cards (full data)
    pub fn get_unowned_cards(&self) -> Vec<&Card> {
        self.cards
            .iter()
            .filter(|c| !self.owned_card_ids.contains(&c.id))
            .collect()
    }

    /// Clear user card data (for logout)
    pub fn clear_user_cards(&mut self) {
        self.owned_card_ids.clear();
    }
}
