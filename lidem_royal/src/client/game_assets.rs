use bevy::prelude::*;
use std::collections::HashMap;

/// Types d'animations disponibles pour les troupes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimationType {
    WalkBack,
    WalkFront,
    WalkSide,
    WalkSideBack,
}

impl AnimationType {
    /// Retourne le nom du dossier correspondant
    pub fn folder_name(&self) -> &'static str {
        match self {
            AnimationType::WalkBack => "walk_back",
            AnimationType::WalkFront => "walk_front",
            AnimationType::WalkSide => "walk_side",
            AnimationType::WalkSideBack => "walk_side_back",
        }
    }

    /// Toutes les animations disponibles
    pub fn all() -> &'static [AnimationType] {
        &[
            AnimationType::WalkBack,
            AnimationType::WalkFront,
            AnimationType::WalkSide,
            AnimationType::WalkSideBack,
        ]
    }
}

/// Frames d'une animation
#[derive(Clone)]
pub struct AnimationFrames {
    pub frames: Vec<Handle<Image>>,
    pub frame_count: usize,
}

impl AnimationFrames {
    pub fn get_frame(&self, index: usize) -> Option<Handle<Image>> {
        self.frames.get(index % self.frame_count).cloned()
    }
}

/// Données d'une troupe (animations + icône)
#[derive(Clone)]
pub struct TroopAssets {
    pub card_icon: Handle<Image>,
    pub animations: HashMap<AnimationType, AnimationFrames>,
}

/// Cache des assets de jeu (troupes, cartes, etc.)
#[derive(Resource, Default)]
pub struct GameAssetCache {
    troops: HashMap<String, TroopAssets>,
    loading_troops: Vec<String>,
}

impl GameAssetCache {
    /// Charge une troupe par son ID
    /// Convention:
    ///   - Icône: assets/cards/{troop_id}.png
    ///   - Animations: assets/troops/{troop_id}/{animation_type}/01.png, 02.png, ...
    pub fn load_troop(&mut self, troop_id: &str, asset_server: &AssetServer) {
        if self.troops.contains_key(troop_id) || self.loading_troops.contains(&troop_id.to_string()) {
            return;
        }

        self.loading_troops.push(troop_id.to_string());

        // Charge l'icône de la carte
        let card_icon = asset_server.load(format!("cards/{}.png", troop_id));

        // Charge toutes les animations
        let mut animations = HashMap::new();

        for anim_type in AnimationType::all() {
            let frames = self.load_animation_frames(troop_id, *anim_type, asset_server);
            animations.insert(*anim_type, frames);
        }

        self.troops.insert(troop_id.to_string(), TroopAssets {
            card_icon,
            animations,
        });
    }

    /// Charge les frames d'une animation
    fn load_animation_frames(
        &self,
        troop_id: &str,
        anim_type: AnimationType,
        asset_server: &AssetServer,
    ) -> AnimationFrames {
        let folder = anim_type.folder_name();
        let frame_count = match troop_id {
            "soldier" => 33,
            "dog" => 18,
            _ => 1,
        };

        let mut frames = Vec::with_capacity(frame_count);

        for i in 1..=frame_count {
            let path = format!("troops/{}/{}/{:02}.png", troop_id, folder, i);
            frames.push(asset_server.load(&path));
        }

        AnimationFrames { frames, frame_count }
    }

    /// Récupère les assets d'une troupe
    pub fn get_troop(&self, troop_id: &str) -> Option<&TroopAssets> {
        self.troops.get(troop_id)
    }

    /// Récupère l'icône d'une carte
    pub fn get_card_icon(&self, troop_id: &str) -> Option<Handle<Image>> {
        self.troops.get(troop_id).map(|t| t.card_icon.clone())
    }

    /// Récupère une frame d'animation spécifique
    pub fn get_animation_frame(
        &self,
        troop_id: &str,
        anim_type: AnimationType,
        frame_index: usize,
    ) -> Option<Handle<Image>> {
        self.troops
            .get(troop_id)
            .and_then(|t| t.animations.get(&anim_type))
            .and_then(|a| a.get_frame(frame_index))
    }

    /// Récupère toutes les frames d'une animation
    pub fn get_animation(&self, troop_id: &str, anim_type: AnimationType) -> Option<&AnimationFrames> {
        self.troops
            .get(troop_id)
            .and_then(|t| t.animations.get(&anim_type))
    }

    /// Vérifie si une troupe est chargée
    pub fn is_troop_loaded(&self, troop_id: &str) -> bool {
        self.troops.contains_key(troop_id)
    }

    /// Liste des troupes disponibles (pour l'instant hardcodé, plus tard depuis la BDD)
    pub fn available_troops() -> &'static [&'static str] {
        &["soldier", "dog"]
    }

    /// Précharge toutes les troupes connues
    pub fn preload_all_troops(&mut self, asset_server: &AssetServer) {
        for troop_id in Self::available_troops() {
            self.load_troop(troop_id, asset_server);
        }
    }
}
