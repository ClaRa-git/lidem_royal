use bevy::prelude::*;
use super::cache::GameCache;

/// Bevy resource wrapper for GameCache
#[derive(Resource)]
pub struct GameData {
    cache: GameCache,
}

impl GameData {
    pub fn new() -> Self {
        Self {
            cache: GameCache::new(),
        }
    }

    /// Get reference to the cache
    pub fn cache(&self) -> &GameCache {
        &self.cache
    }

    /// Get mutable reference to the cache
    pub fn cache_mut(&mut self) -> &mut GameCache {
        &mut self.cache
    }

    /// Check if game data is loaded
    pub fn is_loaded(&self) -> bool {
        self.cache.is_loaded()
    }

    /// Load user's cards into the cache
    pub async fn load_user_cards(&mut self, token: &str) -> Result<(), String> {
        self.cache.load_user_cards(token).await
    }

    /// Clear user data (for logout)
    pub fn clear_user_data(&mut self) {
        self.cache.clear_user_cards();
    }
}

impl Default for GameData {
    fn default() -> Self {
        Self::new()
    }
}

/// System to load game data at startup
pub async fn load_game_data() -> Result<GameData, String> {
    let mut game_data = GameData::new();
    game_data.cache_mut().load().await?;
    Ok(game_data)
}

/// Example: Bevy system that waits for game data to be loaded
pub fn check_game_data_loaded(game_data: Res<GameData>) {
    if game_data.is_loaded() {
        println!("Game data is ready!");
        // Proceed to next screen, enable gameplay, etc.
    } else {
        println!("Waiting for game data to load...");
    }
}

/// Example: Bevy system that uses card data
pub fn display_cards_example(game_data: Res<GameData>) {
    if !game_data.is_loaded() {
        return;
    }

    let all_cards = game_data.cache().get_all_cards();
    println!("Available cards: {}", all_cards.len());

    // Example: Get a specific card by ID
    if let Some(card) = game_data.cache().get_card(1) {
        println!("Card: {} (Cost: {})", card.label, card.elixir_cost);
    }

    // Example: Get all legendary cards
    let legendary_cards = game_data.cache().get_cards_by_rarity("legendary");
    println!("Legendary cards: {}", legendary_cards.len());
}

/// Example: Bevy system that uses arena data
pub fn display_arena_for_player(game_data: Res<GameData>) {
    if !game_data.is_loaded() {
        return;
    }

    // Example: Get arena for player with 1000 trophies
    let player_trophies = 1000;
    if let Some(arena) = game_data.cache().get_arena_for_trophies(player_trophies) {
        println!("Player is in arena: {}", arena.name);
    }
}
