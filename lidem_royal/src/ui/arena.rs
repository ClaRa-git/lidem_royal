use super::AppState;
use bevy::prelude::*;
use bevy::audio::{AudioSink, Volume};
use super::settings::AudioSettings;
use bevy::tasks::AsyncComputeTaskPool;
use crate::ui::timer::CombatManager;
use crate::ui::end_game::EndGameData;

/* ===================== Components ===================== */

use crate::components::{
    deck_battle::{setup_deck_ui, deck_cooldown_system, setup_elixir_bar, bind_overlays_to_cards, CardData},
    elixir::elixir_regen_system,
    card::DeckCard,
};

// Constantes de la grille
pub const GRID_COLS: usize = 44;        // Nombre de colonnes
pub const GRID_ROWS: usize = 88;        // Nombre de lignes
const GRID_LINE_WIDTH: f32 = 1.0;       // Épaisseur des lignes de la grille
const GRID_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.5); // Couleur des lignes (blanc semi-transparent)

// Health bar sizing (modifiable)
const HEALTH_BAR_WIDTH: f32 = 20.0;
const HEALTH_BAR_HEIGHT: f32 = 4.0;
const HEALTH_BAR_Y_OFFSET: f32 = 22.0;

// Tower health bar sizing - ajusté pour les tours plus petites
const TOWER_HEALTH_BAR_WIDTH: f32 = 24.0;
const TOWER_HEALTH_BAR_HEIGHT: f32 = 4.0;
const TOWER_HEALTH_BAR_Y_OFFSET: f32 = 14.0;

// Tower constants - taille réduite pour correspondre à ~2x2 cellules de grille
const TOWER_SIZE: f32 = 18.0;
const TOWER_HEALTH: f32 = 3000.0;
// Offsets pour les tours - gauche et droite séparés
const TOWER_LEFT_OFFSET_X: f32 = -2.0;  // Tour gauche décalée vers la gauche
const TOWER_RIGHT_OFFSET_X: f32 = 2.0;  // Tour droite décalée vers la droite
const TOWER_OFFSET_Y: f32 = 3.0;        // Décalage vertical (bleu vers le haut, rouge vers le bas)
// Rayon d'obstacle autour des tours pour le pathfinding (en cellules)
const TOWER_OBSTACLE_RADIUS: i32 = 2;

// Map layout constants - positions des tours en coordonnées de grille
// Le joueur est en haut (rows 0-43), l'ennemi en bas (rows 44-87)
// Seulement 2 tours par côté (pas de tour centrale/roi)
const PLAYER_LEFT_TOWER_COL: usize = 8;
const PLAYER_LEFT_TOWER_ROW: usize = 20;
const PLAYER_RIGHT_TOWER_COL: usize = 35;
const PLAYER_RIGHT_TOWER_ROW: usize = 20;

const ENEMY_LEFT_TOWER_COL: usize = 8;
const ENEMY_LEFT_TOWER_ROW: usize = 67;
const ENEMY_RIGHT_TOWER_COL: usize = 35;
const ENEMY_RIGHT_TOWER_ROW: usize = 67;

// Ponts - positions des passages sur la rivière (row 44 = milieu)
const BRIDGE_LEFT_COL_START: usize = 6;
const BRIDGE_LEFT_COL_END: usize = 12;
const BRIDGE_RIGHT_COL_START: usize = 32;
const BRIDGE_RIGHT_COL_END: usize = 38;
const RIVER_ROW: usize = 44;

// Zone de jeu (en pourcentage de l'écran) - À ajuster selon votre image
const PLAY_AREA_LEFT: f32 = 0.33;       // 10% depuis la gauche
const PLAY_AREA_RIGHT: f32 = 0.63;      // 90% depuis la gauche (donc 80% de largeur)
const PLAY_AREA_TOP: f32 = 0.37;        // 18% depuis le haut
const PLAY_AREA_BOTTOM: f32 = 0.62;     // 88% depuis le haut (donc 70% de hauteur)

/// Type de contenu d'une cellule
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CellContent {
    #[default]
    Empty,
    Obstacle,
    Tower,
    Path,       // Chemin pour les ennemis
    SpawnPoint, // Point d'apparition des ennemis
    EndPoint,   // Point d'arrivée (à défendre)
}

/// Représente une cellule de la grille
#[derive(Clone, Copy, Debug)]
pub struct GridCell {
    pub col: usize,
    pub row: usize,
    pub content: CellContent,
}

/// Resource contenant les données de la grille
#[derive(Resource)]
pub struct ArenaGrid {
    pub cells: Vec<Vec<GridCell>>,
    pub cell_width: f32,
    pub cell_height: f32,
    pub window_width: f32,
    pub window_height: f32,
    // Coordonnées de la zone de jeu en pixels (depuis le centre de l'écran)
    pub play_area_x: f32,      // Position X du coin supérieur gauche
    pub play_area_y: f32,      // Position Y du coin supérieur gauche
    pub play_area_width: f32,  // Largeur de la zone de jeu
    pub play_area_height: f32, // Hauteur de la zone de jeu
}

impl ArenaGrid {
    /// Crée une nouvelle grille vide centrée sur la zone de jeu
    pub fn new(window_width: f32, window_height: f32) -> Self {
        // Calculer la zone de jeu en pixels
        let play_area_width = (PLAY_AREA_RIGHT - PLAY_AREA_LEFT) * window_width;
        let play_area_height = (PLAY_AREA_BOTTOM - PLAY_AREA_TOP) * window_height;
        
        // Position du coin supérieur gauche de la zone de jeu (en coordonnées centrées)
        let play_area_x = -window_width / 2.0 + PLAY_AREA_LEFT * window_width;
        let play_area_y = window_height / 2.0 - PLAY_AREA_TOP * window_height;

        let cell_width = play_area_width / GRID_COLS as f32;
        let cell_height = play_area_height / GRID_ROWS as f32;

        let mut cells = Vec::with_capacity(GRID_ROWS);
        for row in 0..GRID_ROWS {
            let mut row_cells = Vec::with_capacity(GRID_COLS);
            for col in 0..GRID_COLS {
                row_cells.push(GridCell {
                    col,
                    row,
                    content: CellContent::Empty,
                });
            }
            cells.push(row_cells);
        }

        Self {
            cells,
            cell_width,
            cell_height,
            window_width,
            window_height,
            play_area_x,
            play_area_y,
            play_area_width,
            play_area_height,
        }
    }

    /// Obtient une cellule par ses coordonnées
    pub fn get_cell(&self, col: usize, row: usize) -> Option<&GridCell> {
        self.cells.get(row).and_then(|r| r.get(col))
    }

    /// Modifie le contenu d'une cellule
    pub fn set_cell_content(&mut self, col: usize, row: usize, content: CellContent) {
        if let Some(cell) = self.cells.get_mut(row).and_then(|r| r.get_mut(col)) {
            cell.content = content;
        }
    }

    /// Convertit une position écran (pixels) en coordonnées de grille (col, row)
    pub fn screen_to_grid(&self, screen_pos: Vec2) -> Option<(usize, usize)> {
        // Vérifier si la position est dans la zone de jeu
        let local_x = screen_pos.x - self.play_area_x;
        let local_y = self.play_area_y - screen_pos.y; // Y inversé (haut = row 0)

        if local_x < 0.0 || local_y < 0.0 {
            return None;
        }

        if local_x > self.play_area_width || local_y > self.play_area_height {
            return None;
        }

        let col = (local_x / self.cell_width) as usize;
        let row = (local_y / self.cell_height) as usize;

        if col < GRID_COLS && row < GRID_ROWS {
            Some((col, row))
        } else {
            None
        }
    }

    /// Convertit des coordonnées de grille en position écran (centre de la cellule)
    pub fn grid_to_screen(&self, col: usize, row: usize) -> Vec2 {
        let x = self.play_area_x + (col as f32 + 0.5) * self.cell_width;
        let y = self.play_area_y - (row as f32 + 0.5) * self.cell_height;
        Vec2::new(x, y)
    }

    /// Vérifie si une cellule est traversable (pour le pathfinding)
    pub fn is_walkable(&self, col: usize, row: usize) -> bool {
        match self.get_cell(col, row) {
            Some(cell) => matches!(cell.content, CellContent::Empty | CellContent::Path | CellContent::SpawnPoint | CellContent::EndPoint),
            None => false,
        }
    }

    pub fn init_obstacles(&mut self) {
        // Rivière au milieu (ligne 44) - obstacle sauf aux ponts
        for col in 0..GRID_COLS {
            self.set_cell_content(col, RIVER_ROW, CellContent::Obstacle);
            // Ajouter une rangée supplémentaire pour la rivière
            if RIVER_ROW > 0 {
                self.set_cell_content(col, RIVER_ROW - 1, CellContent::Obstacle);
            }
            if RIVER_ROW + 1 < GRID_ROWS {
                self.set_cell_content(col, RIVER_ROW + 1, CellContent::Obstacle);
            }
        }

        // Pont gauche - chemin traversable
        for col in BRIDGE_LEFT_COL_START..=BRIDGE_LEFT_COL_END {
            self.set_cell_content(col, RIVER_ROW, CellContent::Path);
            if RIVER_ROW > 0 {
                self.set_cell_content(col, RIVER_ROW - 1, CellContent::Path);
            }
            if RIVER_ROW + 1 < GRID_ROWS {
                self.set_cell_content(col, RIVER_ROW + 1, CellContent::Path);
            }
        }

        // Pont droit - chemin traversable
        for col in BRIDGE_RIGHT_COL_START..=BRIDGE_RIGHT_COL_END {
            self.set_cell_content(col, RIVER_ROW, CellContent::Path);
            if RIVER_ROW > 0 {
                self.set_cell_content(col, RIVER_ROW - 1, CellContent::Path);
            }
            if RIVER_ROW + 1 < GRID_ROWS {
                self.set_cell_content(col, RIVER_ROW + 1, CellContent::Path);
            }
        }

        // Marquer les zones autour des tours comme obstacles (zone élargie pour le pathfinding)
        self.mark_tower_area(PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW);
        self.mark_tower_area(PLAYER_RIGHT_TOWER_COL, PLAYER_RIGHT_TOWER_ROW);
        self.mark_tower_area(ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW);
        self.mark_tower_area(ENEMY_RIGHT_TOWER_COL, ENEMY_RIGHT_TOWER_ROW);
    }

    /// Marque une zone carrée autour d'une tour comme obstacle
    fn mark_tower_area(&mut self, center_col: usize, center_row: usize) {
        let radius = TOWER_OBSTACLE_RADIUS;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let col = center_col as i32 + dx;
                let row = center_row as i32 + dy;

                if col >= 0 && col < GRID_COLS as i32 && row >= 0 && row < GRID_ROWS as i32 {
                    let col = col as usize;
                    let row = row as usize;
                    // Le centre est marqué Tower, les autres sont Obstacle
                    if dx == 0 && dy == 0 {
                        self.set_cell_content(col, row, CellContent::Tower);
                    } else {
                        self.set_cell_content(col, row, CellContent::Obstacle);
                    }
                }
            }
        }
    }

    /// Libère la zone d'une tour (elle redevient traversable)
    pub fn clear_tower_area(&mut self, center_col: usize, center_row: usize) {
        let radius = TOWER_OBSTACLE_RADIUS;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let col = center_col as i32 + dx;
                let row = center_row as i32 + dy;

                if col >= 0 && col < GRID_COLS as i32 && row >= 0 && row < GRID_ROWS as i32 {
                    let col = col as usize;
                    let row = row as usize;
                    self.set_cell_content(col, row, CellContent::Empty);
                }
            }
        }
    }
    /// Trouve le pont le plus proche pour une position donnée
    pub fn find_nearest_bridge(&self, col: usize) -> (usize, usize) {
        let bridge_left_center = (BRIDGE_LEFT_COL_START + BRIDGE_LEFT_COL_END) / 2;
        let bridge_right_center = (BRIDGE_RIGHT_COL_START + BRIDGE_RIGHT_COL_END) / 2;

        if (col as i32 - bridge_left_center as i32).abs()
            < (col as i32 - bridge_right_center as i32).abs()
        {
            (bridge_left_center, RIVER_ROW)
        } else {
            (bridge_right_center, RIVER_ROW)
        }
    }

    /// Trouve une cellule d'attaque devant la tour (priorité selon le côté attaquant)
    pub fn find_attack_cell(&self, tower: (usize, usize), attacker_side: Side) -> (usize, usize) {
        let (col, row) = tower;

        let candidates: &[(i32, i32)] = match attacker_side {
            // Le joueur attaque vers le bas, donc "devant" la tour ennemie = au-dessus
            Side::Player => &[(0, -1), (-1, -1), (1, -1), (-1, 0), (1, 0), (0, 1)],
            // L'ennemi attaque vers le haut, donc "devant" la tour du joueur = en-dessous
            Side::Enemy => &[(0, 1), (-1, 1), (1, 1), (-1, 0), (1, 0), (0, -1)],
        };

        for (dx, dy) in candidates.iter() {
            let new_col = col as i32 + dx;
            let new_row = row as i32 + dy;

            if new_col < 0 || new_row < 0
                || new_col >= GRID_COLS as i32
                || new_row >= GRID_ROWS as i32 {
                continue;
            }

            let next = (new_col as usize, new_row as usize);
            if self.is_walkable(next.0, next.1) {
                return next;
            }
        }

        // Fallback: viser la tour directement si aucune case adjacente n'est disponible
        (col, row)
    }

    /// Algorithme de pathfinding A* - utilise uniquement les directions cardinales
    /// pour éviter les mouvements diagonaux étranges
    pub fn find_path(&self, start: (usize, usize), goal: (usize, usize)) -> Vec<(usize, usize)> {
        use std::collections::{BinaryHeap, HashMap};
        use std::cmp::Ordering;

        #[derive(Clone, Eq, PartialEq)]
        struct Node {
            pos: (usize, usize),
            cost: usize,
            priority: usize,
        }

        impl Ord for Node {
            fn cmp(&self, other: &Self) -> Ordering {
                other.priority.cmp(&self.priority)
            }
        }

        impl PartialOrd for Node {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        // Heuristique Manhattan pour directions cardinales
        fn heuristic(a: (usize, usize), b: (usize, usize)) -> usize {
            ((a.0 as i32 - b.0 as i32).abs() + (a.1 as i32 - b.1 as i32).abs()) as usize
        }

        let mut open_set = BinaryHeap::new();
        let mut came_from: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
        let mut cost_so_far: HashMap<(usize, usize), usize> = HashMap::new();

        open_set.push(Node {
            pos: start,
            cost: 0,
            priority: heuristic(start, goal),
        });
        cost_so_far.insert(start, 0);

        // Seulement les 4 directions cardinales pour des chemins plus naturels
        let directions: [(i32, i32); 4] = [
            (0, 1),   // Bas
            (0, -1),  // Haut
            (1, 0),   // Droite
            (-1, 0),  // Gauche
        ];

        while let Some(current) = open_set.pop() {
            if current.pos == goal {
                // Reconstruire le chemin
                let mut path = vec![goal];
                let mut current_pos = goal;
                while let Some(&prev) = came_from.get(&current_pos) {
                    path.push(prev);
                    current_pos = prev;
                }
                path.reverse();
                // Simplifier le chemin en supprimant les points intermédiaires alignés
                return simplify_path(path);
            }

            for (dx, dy) in directions.iter() {
                let new_col = current.pos.0 as i32 + dx;
                let new_row = current.pos.1 as i32 + dy;

                if new_col < 0 || new_row < 0
                    || new_col >= GRID_COLS as i32
                    || new_row >= GRID_ROWS as i32 {
                    continue;
                }

                let next = (new_col as usize, new_row as usize);

                // Vérifier si la cellule est traversable (sauf si c'est la destination - tour)
                if !self.is_walkable(next.0, next.1) && next != goal {
                    continue;
                }

                // Coût uniforme pour les directions cardinales
                let move_cost = 10;
                let new_cost = cost_so_far[&current.pos] + move_cost;

                if !cost_so_far.contains_key(&next) || new_cost < cost_so_far[&next] {
                    cost_so_far.insert(next, new_cost);
                    let priority = new_cost + heuristic(next, goal);
                    open_set.push(Node {
                        pos: next,
                        cost: new_cost,
                        priority,
                    });
                    came_from.insert(next, current.pos);
                }
            }
        }

        // Pas de chemin trouvé, retourner un chemin direct
        vec![start, goal]
    }
}

/// Simplifie un chemin en supprimant les points intermédiaires sur une même ligne
fn simplify_path(path: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    if path.len() <= 2 {
        return path;
    }

    let mut simplified = Vec::new();
    simplified.push(path[0]);

    for i in 1..path.len() - 1 {
        let prev = path[i - 1];
        let curr = path[i];
        let next = path[i + 1];

        // Calculer les directions
        let dir1 = ((curr.0 as i32 - prev.0 as i32), (curr.1 as i32 - prev.1 as i32));
        let dir2 = ((next.0 as i32 - curr.0 as i32), (next.1 as i32 - curr.1 as i32));

        // Si la direction change, garder ce point
        if dir1 != dir2 {
            simplified.push(curr);
        }
    }

    simplified.push(*path.last().unwrap());
    simplified
}

#[derive(Component)]
pub struct ArenaScreen;

#[derive(Component)]
struct GridLine;

#[derive(Component)]
struct PauseButton;

#[derive(Component)]
struct QuitButton;

#[derive(Component)]
struct PauseIcon;

#[derive(Component)]
struct QuitPopup;

#[derive(Component)]
struct ConfirmQuitButton;

#[derive(Component)]
struct CancelQuitButton;

/// Marqueur pour la musique de combat (en boucle pendant la partie).
#[derive(Component)]
struct BattleMusic;

// Card drag & drop components
#[derive(Component)]
struct CardDragPreview;

#[derive(Resource, Default)]
struct DragState {
    dragging: bool,
    card_id: usize,
    preview_entity: Option<Entity>,
}

// Troop components
#[derive(Component)]
struct Troop {
    id: usize,
    health: f32,
    max_health: f32,
    side: Side,
    range: f32,           // Portée d'attaque
    damage: f32,          // Dégâts par attaque
    attack_speed: f32,    // Attaques par seconde
    target_preference: TargetPreference,
    movement_speed: f32,  // Vitesse de mouvement
}

#[derive(Component)]
struct TroopMovement {
    direction: Vec2,
    path: Vec<(usize, usize)>,  // Chemin calculé par pathfinding
    current_path_index: usize,   // Index actuel dans le chemin
}

/// Composant pour le timer d'attaque
#[derive(Component)]
struct AttackTimer(Timer);

/// Entité cible actuelle
#[derive(Component)]
struct CurrentTarget(Option<Entity>);

/// Direction d'animation de la troupe
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AnimationDirection {
    #[default]
    Front,   // Vers le bas (walk_front)
    Back,    // Vers le haut (walk_back)
    Left,    // Vers la gauche (walk_left)
    Right,   // Vers la droite (walk_right)
}

#[derive(Component)]
struct TroopAnimation {
    timer: Timer,
    current_frame: usize,
    frames_front: Vec<Handle<Image>>,
    frames_back: Vec<Handle<Image>>,
    current_direction: AnimationDirection,
}

// Health bar components (children of a Troop entity)
#[derive(Component)]
struct HealthBarBg;

#[derive(Component)]
struct HealthBarFg;

// Timer used to fade-out and despawn dead troops
#[derive(Component)]
struct DeathTimer(Timer);

/// Texte de dégâts flottant
#[derive(Component)]
struct DamageText {
    timer: Timer,
    initial_y: f32,
}

#[derive(Resource)]
struct EnemySpawnTimer(Timer);

impl Default for EnemySpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(3.5, TimerMode::Repeating))
    }
}

/// Indique le côté (joueur ou ennemi)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Player,  // Joueur (bleu) - spawn en haut, va vers le bas
    Enemy,   // Ennemi (rouge) - spawn en bas, va vers le haut
}

/// Type de tour
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TowerType {
    Princess,  // Tours princesses (gauche/droite)
    King,      // Tour du roi (centrale)
}

/// Composant pour les tours
#[derive(Component)]
pub struct Tower {
    pub side: Side,
    pub tower_type: TowerType,
    pub health: f32,
    pub max_health: f32,
    pub grid_col: usize,
    pub grid_row: usize,
}

/// Marker pour la barre de vie de la tour
#[derive(Component)]
struct TowerHealthBarBg;

#[derive(Component)]
struct TowerHealthBarFg;

/// Type de cible préféré pour une troupe
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TargetPreference {
    #[default]
    Ground,      // Cible au sol uniquement
    Air,         // Cible aérienne uniquement
    GroundAir,   // Les deux
    Buildings,   // Cible les bâtiments en priorité
}
/*
// Card data structure
struct CardData {
    id: usize,
    name: String,
    cost: f32,
    troop_id: String,
}

impl CardData {
    fn get_test_cards() -> Vec<Self> {
        vec![
            CardData {
                id: 0,
                name: "Dog".to_string(),
                cost: 1.0,
                troop_id: "dog".to_string(),
            },
            CardData {
                id: 1,
                name: "Soldier".to_string(),
                cost: 2.0,
                troop_id: "soldier".to_string(),
            },
            CardData {
                id: 2,
                name: "Dog".to_string(),
                cost: 1.0,
                troop_id: "dog".to_string(),
            },
            CardData {
                id: 3,
                name: "Soldier".to_string(),
                cost: 2.0,
                troop_id: "soldier".to_string(),
            },
        ]
    }
}
*/

// Event for card play
#[derive(Event)]
struct PlayCardEvent {
    card_id: usize,
    position: Vec2,
}

// Event for damage display
#[derive(Event)]
struct DamageEvent {
    position: Vec2,
    damage: f32,
}

/* ===================== Resources ===================== */

#[derive(Resource, Default)]
struct GamePaused(bool);

#[derive(Resource, Default)]
struct QuitConfirmationOpen(bool);

/* ===================== Plugin ===================== */

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GamePaused>()
            .init_resource::<QuitConfirmationOpen>()
            .init_resource::<DragState>()
            .init_resource::<EnemySpawnTimer>()
            .add_event::<PlayCardEvent>()
            .add_event::<DamageEvent>()
            .add_systems(OnEnter(AppState::Arena), (
                setup_camera,
                setup_arena,
                setup_deck_ui,
                bind_overlays_to_cards,
                setup_elixir_bar,
            ))
            .add_systems(
                Update,
                (
                    handle_button_clicks,
                    handle_quit_popup_buttons,
                    update_pause_icon,
                    update_battle_music_volume,
                    elixir_regen_system,
                    handle_card_drag,
                    spawn_troop_system,
                    enemy_spawn_system,
                    deck_cooldown_system,
                )
                    .run_if(in_state(AppState::Arena)),
            )
            .add_systems(
                Update,
                (
                    troop_movement_system,
                    update_health_bars_system,
                    update_tower_health_bars_system,
                    troop_animation_system,
                    troop_targeting_system,
                    troop_attack_system,
                    spawn_damage_text_system,
                    damage_text_system,
                    handle_deaths_system,
                    handle_tower_deaths_system,
                    process_tower_death_timer_system,
                    process_death_timer_system,
                    check_end_game_system,
                )
                    .run_if(in_state(AppState::Arena)),
            )
            .add_systems(OnExit(AppState::Arena), cleanup_arena);
    }
}

/* ===================== Camera ===================== */

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, ArenaScreen));
}

/* ===================== Arena UI ===================== */

fn setup_arena(
     mut commands: Commands,
     asset_server: Res<AssetServer>,
    audio_settings: Res<AudioSettings>,
     windows: Query<&Window>,
 ) {
     let window = windows.single();
     let window_width = window.width();
     let window_height = window.height();
 
     // Construire la grille localement, l'utiliser pour créer l'UI puis l'insérer en ressource.
     let mut arena_grid = ArenaGrid::new(window_width, window_height);
     arena_grid.init_obstacles();
 
     // Charger le background de la map
     let bg_handle = asset_server.load("images/icons/map1.png");

     // Sprite background qui remplit toute la fenêtre
     commands.spawn((
         Sprite {
             image: bg_handle.clone(),
             custom_size: Some(Vec2::new(window_width, window_height)),
             color: Color::WHITE,
             ..Default::default()
         },
         Transform::from_xyz(0.0, 0.0, 0.0),
         ArenaScreen,
     ));

     // --- Spawner les tours ---
    spawn_towers(&mut commands, &arena_grid);

     // Musique de combat en boucle
     let music_handle = asset_server.load("sounds/music_battle.mp3");
     commands.spawn((
         AudioPlayer::new(music_handle),
         PlaybackSettings {
             volume: Volume::new(audio_settings.music_volume),
             ..PlaybackSettings::LOOP
         },
         BattleMusic,
         ArenaScreen,
     ));

    // --- Grid & UI (utiliser l'instance locale arena_grid) ---
     let grid = &arena_grid;
     let cell_width = grid.cell_width;
     let cell_height = grid.cell_height;
     let play_area_width = grid.play_area_width;
     let play_area_height = grid.play_area_height;
 
     // Position de départ de la grille (coin supérieur gauche de la zone de jeu)
     let start_x = grid.play_area_x;
     let start_y = grid.play_area_y;
 
     // Dessiner les lignes verticales (GRID_COLS + 1 lignes)
     for col in 0..=GRID_COLS {
         let x = start_x + (col as f32 * cell_width);
         let center_y = start_y - play_area_height / 2.0;
         commands.spawn((
             Sprite {
                 color: GRID_COLOR,
                 custom_size: Some(Vec2::new(GRID_LINE_WIDTH, play_area_height)),
                 ..Default::default()
             },
             Transform::from_xyz(x, center_y, 2.0),
             ArenaScreen,
             GridLine,
         ));
     }
 
     // Dessiner les lignes horizontales (GRID_ROWS + 1 lignes)
     for row in 0..=GRID_ROWS {
         let y = start_y - (row as f32 * cell_height);
         let center_x = start_x + play_area_width / 2.0;
         commands.spawn((
             Sprite {
                 color: GRID_COLOR,
                 custom_size: Some(Vec2::new(play_area_width, GRID_LINE_WIDTH)),
                 ..Default::default()
             },
             Transform::from_xyz(center_x, y, 2.0),
             ArenaScreen,
             GridLine,
         ));
     }
 
     let pause_icon = asset_server.load("ui/icon_pause.png");
     let quit_icon = asset_server.load("ui/icon_quit.png");

     let icon_size = Val::Px(36.0);

     commands
         .spawn((
             Node {
                 width: Val::Px(window.width()),
                 height: Val::Px(window.height()),
                 position_type: PositionType::Absolute,
                 ..default()
             },
             ArenaScreen,
         ))
         .with_children(|parent| {
             /* ---------- Top-right buttons ---------- */
             parent
                 .spawn((
                     Node {
                         position_type: PositionType::Absolute,
                         top: Val::Px(20.0),
                         right: Val::Px(20.0),
                         width: Val::Px(140.0),
                         height: Val::Px(64.0),
                         flex_direction: FlexDirection::Row,
                         justify_content: JustifyContent::SpaceBetween,
                         align_items: AlignItems::Center,
                         ..default()
                     },
                     ArenaScreen,
                 ))
                 .with_children(|btn_parent| {
                     spawn_pause_button(btn_parent, pause_icon, icon_size);
                     spawn_icon_button(btn_parent, quit_icon, icon_size, QuitButton);
                 });
         });
 
    // Insérer la resource après avoir construit l'UI (on a utilisé arena_grid par référence ci-dessus)
    commands.insert_resource(arena_grid);
 }
 
/* ===================== Buttons ===================== */

fn spawn_pause_button(
    parent: &mut ChildBuilder,
    icon: Handle<Image>,
    icon_size: Val,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(56.0),
                height: Val::Px(56.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Button,
            PauseButton,
        ))
        .with_children(|b| {
            b.spawn((
                Node {
                    width: icon_size,
                    height: icon_size,
                    ..default()
                },
                ImageNode::new(icon),
                PauseIcon,
            ));
        });
}

fn update_battle_music_volume(
    audio_settings: Res<AudioSettings>,
    music_query: Query<&AudioSink, With<BattleMusic>>,
) {
    if !audio_settings.is_changed() {
        return;
    }

    for sink in &music_query {
        sink.set_volume(audio_settings.music_volume);
    }
}

fn spawn_icon_button<C: Component>(
    parent: &mut ChildBuilder,
    icon: Handle<Image>,
    icon_size: Val,
    component: C,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(56.0),
                height: Val::Px(56.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Button,
            component,
        ))
        .with_children(|b| {
            b.spawn((
                Node {
                    width: icon_size,
                    height: icon_size,
                    ..default()
                },
                ImageNode::new(icon),
            ));
        });
}

/* ===================== Logic ===================== */

fn handle_button_clicks(
    query: Query<
        (&Interaction, Option<&PauseButton>, Option<&QuitButton>),
        (Changed<Interaction>, With<Button>),
    >,
    mut paused: ResMut<GamePaused>,
    mut quit_popup: ResMut<QuitConfirmationOpen>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut timer_manager: ResMut<CombatManager>,
) {
    // Préparer le pool et les données immuables une seule fois
    let pool = AsyncComputeTaskPool::get();
    let current_game_id = 1;
    let token = "votre_token".to_string();

    for (interaction, pause_opt, quit_opt) in &query {
        // Ne traiter que les clics pressés
        if *interaction != Interaction::Pressed {
            continue;
        }

        // Pause / Play
        if pause_opt.is_some() {
            paused.0 = !paused.0;
            timer_manager.active = !paused.0;
            let paused_state = paused.0;
            let game_id = current_game_id;
            let token_clone = token.clone();

            // Lancer la requête de pause en tâche asynchrone (fire-and-forget).
            // On passe &token_clone à la fonction qui attend &str.
            pool.spawn(async move {
                let _ = crate::ui::game::pause_button(game_id, &token_clone, paused_state).await;
            })
            .detach();
        }

        // Ouvrir la popup d'abandon
        if quit_opt.is_some() && !quit_popup.0 {
            paused.0 = true;
            timer_manager.active = false;
            quit_popup.0 = true;
            // spawn_quit_popup attend &mut Commands et &Res<AssetServer>
            spawn_quit_popup(&mut commands, &asset_server);
        }
    }

    // IMPORTANT: Ne pas supprimer la resource ArenaGrid ici (cela provoquait des accès ultérieurs)
}

/* ===================== Quit Popup ===================== */

fn spawn_quit_popup(commands: &mut Commands, asset_server: &Res<AssetServer>) {
    let font = asset_server.load("fonts/Bungee-Regular.ttf");
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            QuitPopup,
            ArenaScreen,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Px(420.0),
                        height: Val::Px(180.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(20.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                ))
                .with_children(|popup| {
                    popup.spawn((
                        Text::new("Êtes-vous sûr de vouloir quitter votre partie ?"),
                        TextFont {
                            font: font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    popup
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::SpaceAround,
                                ..default()
                            },
                        ))
                        .with_children(|buttons| {
                            spawn_popup_button(
                                buttons,
                                "Oui",
                                ConfirmQuitButton,
                                &font,
                            );
                            spawn_popup_button(
                                buttons,
                                "Non",
                                CancelQuitButton,
                                &font,
                            );
                        });
                });
        });
}

fn spawn_popup_button<C: Component>(
    parent: &mut ChildBuilder,
    label: &str,
    component: C,
    font: &Handle<Font>,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(120.0),
                height: Val::Px(40.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.25, 0.25)),
            Button,
            component,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

/* ===================== Popup Logic ===================== */

fn handle_quit_popup_buttons(
    query: Query<
        (&Interaction, Option<&ConfirmQuitButton>, Option<&CancelQuitButton>),
        (Changed<Interaction>, With<Button>),
    >,
    mut quit_popup: ResMut<QuitConfirmationOpen>,
    mut paused: ResMut<GamePaused>,
    mut timer_manager: ResMut<CombatManager>,
    mut app_state: ResMut<NextState<AppState>>,
    popup_query: Query<Entity, With<QuitPopup>>,
    mut commands: Commands,
) {
    let current_game_id = 1;
    let token = "votre_token";
    let pool = AsyncComputeTaskPool::get();

    for (interaction, confirm, cancel) in &query {
        if *interaction != Interaction::Pressed {
            continue;
        }

        // ---------- Confirmation Oui ----------
        if confirm.is_some() {
            // Rediriger vers l'accueil
            app_state.set(AppState::Home);
            pool.spawn(async move {
                crate::ui::game::quit_button(current_game_id, token).await;
            })
            .detach();
        }

        // ---------- Annulation ----------
        if cancel.is_some() {
            // Reprendre le jeu si on annule
            paused.0 = false;
            timer_manager.active = true;
        }

        // ---------- Fermer popup ----------
        if confirm.is_some() || cancel.is_some() {
            quit_popup.0 = false;

            for entity in &popup_query {
                commands.entity(entity).despawn_recursive();
            }
        }
    }
}

/* ===================== Pause Icon Update ===================== */

fn update_pause_icon(
    paused: Res<GamePaused>,
    mut icons: Query<&mut ImageNode, With<PauseIcon>>,
    asset_server: Res<AssetServer>,
) {
    if !paused.is_changed() {
        return;
    }

    let icon = if paused.0 {
        asset_server.load("ui/icon_play.png")
    } else {
        asset_server.load("ui/icon_pause.png")
    };

    for mut image in &mut icons {
        image.image = icon.clone();
    }
}

/* ===================== Tower Spawning ===================== */

/// Position de la tour (gauche ou droite)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TowerPosition {
    Left,
    Right,
}

fn spawn_towers(commands: &mut Commands, grid: &ArenaGrid) {
    // Tours du joueur (bleu) - seulement 2 tours princesses
    spawn_single_tower(
        commands, grid,
        PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW,
        Side::Player, TowerType::Princess, TowerPosition::Left,
    );
    spawn_single_tower(
        commands, grid,
        PLAYER_RIGHT_TOWER_COL, PLAYER_RIGHT_TOWER_ROW,
        Side::Player, TowerType::Princess, TowerPosition::Right,
    );

    // Tours de l'ennemi (rouge) - seulement 2 tours princesses
    spawn_single_tower(
        commands, grid,
        ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW,
        Side::Enemy, TowerType::Princess, TowerPosition::Left,
    );
    spawn_single_tower(
        commands, grid,
        ENEMY_RIGHT_TOWER_COL, ENEMY_RIGHT_TOWER_ROW,
        Side::Enemy, TowerType::Princess, TowerPosition::Right,
    );
}

fn spawn_single_tower(
    commands: &mut Commands,
    grid: &ArenaGrid,
    col: usize,
    row: usize,
    side: Side,
    tower_type: TowerType,
    position: TowerPosition,
) {
    let mut pos = grid.grid_to_screen(col, row);

    // Appliquer l'offset X selon la position (gauche/droite)
    let offset_x = match position {
        TowerPosition::Left => TOWER_LEFT_OFFSET_X,
        TowerPosition::Right => TOWER_RIGHT_OFFSET_X,
    };
    pos.x += offset_x;

    // Appliquer l'offset Y selon le côté (joueur/ennemi)
    match side {
        Side::Player => {
            pos.y += TOWER_OFFSET_Y;
        }
        Side::Enemy => {
            pos.y -= TOWER_OFFSET_Y;
        }
    }

    // Couleur selon le côté
    let tower_color = match side {
        Side::Player => Color::srgba(0.2, 0.4, 0.9, 1.0),  // Bleu
        Side::Enemy => Color::srgba(0.9, 0.2, 0.2, 1.0),   // Rouge
    };

    // Taille fixe pour toutes les tours (princesses uniquement)
    let size = TOWER_SIZE;
    let health = TOWER_HEALTH;

    commands.spawn((
        Sprite {
            color: tower_color,
            custom_size: Some(Vec2::new(size, size)),
            ..Default::default()
        },
        Transform::from_xyz(pos.x, pos.y, 5.0),
        Tower {
            side,
            tower_type,
            health,
            max_health: health,
            grid_col: col,
            grid_row: row,
        },
        ArenaScreen,
    ))
    .with_children(|parent| {
        // Barre de vie - fond
        parent.spawn((
            Sprite {
                color: Color::srgba(0.15, 0.15, 0.15, 1.0),
                custom_size: Some(Vec2::new(TOWER_HEALTH_BAR_WIDTH, TOWER_HEALTH_BAR_HEIGHT)),
                ..Default::default()
            },
            Transform::from_xyz(0.0, TOWER_HEALTH_BAR_Y_OFFSET, 1.0),
            Visibility::Visible,
            TowerHealthBarBg,
        ));

        // Barre de vie - foreground
        let fg_color = match side {
            Side::Player => Color::srgba(0.2, 0.8, 0.2, 1.0),  // Vert pour joueur
            Side::Enemy => Color::srgba(0.9, 0.2, 0.2, 1.0),   // Rouge pour ennemi
        };
        parent.spawn((
            Sprite {
                color: fg_color,
                custom_size: Some(Vec2::new(TOWER_HEALTH_BAR_WIDTH, TOWER_HEALTH_BAR_HEIGHT)),
                ..Default::default()
            },
            Transform::from_xyz(0.0, TOWER_HEALTH_BAR_Y_OFFSET, 2.0),
            Visibility::Visible,
            TowerHealthBarFg,
        ));
    });
}

/// Mise à jour des barres de vie des tours
fn update_tower_health_bars_system(
    tower_query: Query<(&Tower, &Children), With<Tower>>,
    mut fg_query: Query<(&mut Sprite, &mut Transform), With<TowerHealthBarFg>>,
) {
    for (tower, children) in tower_query.iter() {
        let pct = if tower.max_health > 0.0 {
            (tower.health / tower.max_health).clamp(0.0, 1.0)
        } else {
            0.0
        };

        for &child in children.iter() {
            if let Ok((mut sprite, mut transform)) = fg_query.get_mut(child) {
                let full_width = TOWER_HEALTH_BAR_WIDTH;
                let height = TOWER_HEALTH_BAR_HEIGHT;
                let new_width = full_width * pct;
                sprite.custom_size = Some(Vec2::new(new_width, height));
                let offset_x = -((full_width - new_width) / 2.0);
                transform.translation.x = offset_x;
            }
        }
    }
}

/// Gère la destruction des tours
fn handle_tower_deaths_system(
    mut commands: Commands,
    mut grid: ResMut<ArenaGrid>,
    asset_server: Res<AssetServer>,
    audio_settings: Res<AudioSettings>,
    query: Query<(Entity, &Tower), Without<DeathTimer>>,
) {
    for (entity, tower) in query.iter() {
        if tower.health <= 0.0 {
            commands.entity(entity).insert(DeathTimer(Timer::from_seconds(0.8, TimerMode::Once)));
            grid.clear_tower_area(tower.grid_col, tower.grid_row);

            if audio_settings.sfx_volume > 0.0 {
                let sfx_handle = asset_server.load("sounds/epic-cinematic-explosion-454857.mp3");
                commands.spawn((
                    AudioPlayer::new(sfx_handle),
                    PlaybackSettings {
                        volume: Volume::new(audio_settings.sfx_volume),
                        ..PlaybackSettings::DESPAWN
                    },
                    ArenaScreen,
                ));
            }
        }
    }
}

fn process_tower_death_timer_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut DeathTimer, &mut Sprite), With<Tower>>,
) {
    for (entity, mut death_timer, mut sprite) in query.iter_mut() {
        death_timer.0.tick(time.delta());

        let ratio = if death_timer.0.duration().as_secs_f32() > 0.0 {
            (death_timer.0.elapsed().as_secs_f32() / death_timer.0.duration().as_secs_f32()).clamp(0.0, 1.0)
        } else {
            1.0
        };

        let alpha = 1.0 - ratio;
        sprite.color = Color::srgba(1.0, 1.0, 1.0, alpha);

        if death_timer.0.finished() {
            commands.entity(entity).despawn_recursive();
        }
    }
}

fn check_end_game_system(
    mut next_state: ResMut<NextState<AppState>>,
    mut end_game_data: ResMut<EndGameData>,
    mut timer_manager: ResMut<CombatManager>,
    towers: Query<&Tower>,
    paused: Res<GamePaused>,
) {
    if paused.0 {
        return;
    }

    let mut player_alive = 0;
    let mut enemy_alive = 0;

    for tower in towers.iter() {
        if tower.health <= 0.0 {
            continue;
        }
        match tower.side {
            Side::Player => player_alive += 1,
            Side::Enemy => enemy_alive += 1,
        }
    }

    if player_alive == 0 || enemy_alive == 0 {
        end_game_data.is_victory = enemy_alive == 0 && player_alive > 0;
        timer_manager.active = false;
        next_state.set(AppState::EndGame);
    }
}

/* ===================== Targeting & Attack Systems ===================== */

/// Système de ciblage des troupes
/// Priorité : 1. Autres troupes ennemies à portée 2. Tours ennemies
fn troop_targeting_system(
    mut troop_query: Query<(Entity, &Troop, &Transform, &mut CurrentTarget), Without<DeathTimer>>,
    enemy_troops_query: Query<(Entity, &Troop, &Transform), Without<DeathTimer>>,
    tower_query: Query<(Entity, &Tower, &Transform), Without<DeathTimer>>,
    paused: Res<GamePaused>,
) {
    if paused.0 {
        return;
    }

    for (troop_entity, troop, transform, mut current_target) in troop_query.iter_mut() {
        let troop_pos = Vec2::new(transform.translation.x, transform.translation.y);
        let attack_range = troop.range * 10.0; // Convertir en pixels

        // Priorité 1: Chercher les troupes ennemies à portée
        let mut best_troop_target: Option<(Entity, f32)> = None;

        for (enemy_entity, enemy_troop, enemy_transform) in enemy_troops_query.iter() {
            // Ne pas se cibler soi-même et cibler uniquement les ennemis
            if enemy_entity == troop_entity || enemy_troop.side == troop.side {
                continue;
            }

            let enemy_pos = Vec2::new(enemy_transform.translation.x, enemy_transform.translation.y);
            let distance = (troop_pos - enemy_pos).length();

            // Trouver la troupe ennemie la plus proche à portée
            if distance <= attack_range {
                match best_troop_target {
                    None => best_troop_target = Some((enemy_entity, distance)),
                    Some((_, best_dist)) if distance < best_dist => {
                        best_troop_target = Some((enemy_entity, distance));
                    }
                    _ => {}
                }
            }
        }

        // Si troupe ennemie trouvée, la cibler
        if let Some((target_entity, _)) = best_troop_target {
            current_target.0 = Some(target_entity);
            continue;
        }

        // Priorité 2: Chercher les tours ennemies à portée
        let mut best_tower_target: Option<(Entity, f32)> = None;

        for (tower_entity, tower, tower_transform) in tower_query.iter() {
            // Cibler uniquement les tours ennemies
            if tower.side == troop.side {
                continue;
            }

            let tower_pos = Vec2::new(tower_transform.translation.x, tower_transform.translation.y);
            let distance = (troop_pos - tower_pos).length();

            // Trouver la tour ennemie la plus proche à portée
            if distance <= attack_range {
                match best_tower_target {
                    None => best_tower_target = Some((tower_entity, distance)),
                    Some((_, best_dist)) if distance < best_dist => {
                        best_tower_target = Some((tower_entity, distance));
                    }
                    _ => {}
                }
            }
        }

        if let Some((target_entity, _)) = best_tower_target {
            current_target.0 = Some(target_entity);
        } else {
            // Pas de cible à portée
            current_target.0 = None;
        }
    }
}

/// Système d'attaque des troupes
fn troop_attack_system(
    time: Res<Time>,
    mut params: ParamSet<(
        Query<(&Troop, &CurrentTarget, &mut AttackTimer), Without<DeathTimer>>,
        Query<(&mut Troop, &Transform), Without<Tower>>,
        Query<(&mut Tower, &Transform)>,
    )>,
    paused: Res<GamePaused>,
    mut damage_events: EventWriter<DamageEvent>,
) {
    if paused.0 {
        return;
    }

    let mut pending_attacks: Vec<(Entity, f32)> = Vec::new();

    {
        let mut troop_query = params.p0();
        for (troop, current_target, mut attack_timer) in troop_query.iter_mut() {
            attack_timer.0.tick(time.delta());

            if !attack_timer.0.just_finished() {
                continue;
            }

            let Some(target_entity) = current_target.0 else {
                continue;
            };

            pending_attacks.push((target_entity, troop.damage));
        }
    }

    if pending_attacks.is_empty() {
        return;
    }

    for (target_entity, damage) in pending_attacks {
        // Essayer d'attaquer une troupe ennemie
        {
            let mut enemy_troops_query = params.p1();
            if let Ok((mut enemy_troop, transform)) = enemy_troops_query.get_mut(target_entity) {
                enemy_troop.health -= damage;
                // Envoyer l'event de dégâts avec la position de la cible
                damage_events.send(DamageEvent {
                    position: Vec2::new(transform.translation.x, transform.translation.y),
                    damage,
                });
                continue;
            }
        }

        // Sinon, essayer d'attaquer une tour
        {
            let mut tower_query = params.p2();
            if let Ok((mut tower, transform)) = tower_query.get_mut(target_entity) {
                tower.health -= damage;
                // Envoyer l'event de dégâts avec la position de la tour
                damage_events.send(DamageEvent {
                    position: Vec2::new(transform.translation.x, transform.translation.y),
                    damage,
                });
            }
        }
    }
}

/* ===================== Card Drag & Drop ===================== */

fn handle_card_drag(
    mut commands: Commands,
    mut drag_state: ResMut<DragState>,
    card_query: Query<(&Interaction, &DeckCard), With<DeckCard>>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    asset_server: Res<AssetServer>,
    grid: Res<ArenaGrid>,
    mut event_writer: EventWriter<PlayCardEvent>,
    preview_query: Query<Entity, With<CardDragPreview>>,
    mut preview_transform_query: Query<&mut Transform, With<CardDragPreview>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    paused: Res<GamePaused>,
) {
    if paused.0 {
        return;
    }

    let window = windows.single();
    let (camera, camera_transform) = camera_query.single();

    // Start dragging when clicking a card
    if !drag_state.dragging {
        for (interaction, card) in card_query.iter() {
            if *interaction == Interaction::Pressed {
                drag_state.dragging = true;
                drag_state.card_id = card.id;
                break;
            }
        }
    }

    // Handle dragging
    if drag_state.dragging && mouse_button.pressed(MouseButton::Left) {
        if let Some(cursor_pos) = window.cursor_position() {
            // Convert screen position to world position
            let world_pos = camera
                .viewport_to_world_2d(camera_transform, cursor_pos)
                .unwrap_or(Vec2::ZERO);

            // Show or update preview
            if drag_state.preview_entity.is_none() {
                let cards = CardData::get_test_cards();
                let card_data = &cards[drag_state.card_id];
                let troop_id = card_data.troop_id.as_str();

                let preview = commands
                    .spawn((
                        Sprite {
                            image: asset_server.load(format!("troops/{}/walk_front/01.png", troop_id)),
                            custom_size: Some(Vec2::new(40.0, 40.0)),
                            color: Color::srgba(1.0, 1.0, 1.0, 0.7),
                            ..default()
                        },
                        Transform::from_xyz(world_pos.x, world_pos.y, 15.0),
                        CardDragPreview,
                        ArenaScreen,
                    ))
                    .id();
                drag_state.preview_entity = Some(preview);
            } else {
                // Update preview position
                if let Ok(mut transform) = preview_transform_query.get_single_mut() {
                    transform.translation = Vec3::new(world_pos.x, world_pos.y, 15.0);
                }
            }
        }
    }

    // Handle release
    if drag_state.dragging && mouse_button.just_released(MouseButton::Left) {
        if let Some(cursor_pos) = window.cursor_position() {
            let world_pos = camera
                .viewport_to_world_2d(camera_transform, cursor_pos)
                .unwrap_or(Vec2::ZERO);

            // Check if position is inside the grid AND in player zone (upper half)
            if let Some((col, row)) = grid.screen_to_grid(world_pos) {
                // Only allow placement in player zone (upper half of grid)
                if row < grid.cells.len() / 2 {
                    // Vérifier si on est sur une tour et trouver la position optimale
                    let spawn_pos = find_optimal_spawn_position(&grid, col, row);
                    let snapped_pos = grid.grid_to_screen(spawn_pos.0, spawn_pos.1);
                    event_writer.send(PlayCardEvent {
                        card_id: drag_state.card_id,
                        position: snapped_pos,
                    });
                }
            }
        }

        // Cleanup preview
        if drag_state.preview_entity.is_some() {
            for entity in preview_query.iter() {
                commands.entity(entity).despawn_recursive();
            }
        }

        drag_state.dragging = false;
        drag_state.preview_entity = None;
    }
}

/// Trouve la position optimale de spawn si le curseur est sur une tour ou obstacle
fn find_optimal_spawn_position(grid: &ArenaGrid, col: usize, row: usize) -> (usize, usize) {
    // Si la position est libre, l'utiliser directement
    if let Some(cell) = grid.get_cell(col, row) {
        if matches!(cell.content, CellContent::Empty | CellContent::Path | CellContent::SpawnPoint) {
            return (col, row);
        }
    }

    // Si on est sur une tour ou obstacle, chercher la meilleure position adjacente
    // Priorité: devant la tour (vers l'ennemi = vers le bas pour le joueur), puis côtés
    let offsets: [(i32, i32); 8] = [
        (0, 1),   // Devant (vers le bas - direction de l'ennemi)
        (0, 2),   // Plus loin devant
        (-1, 1),  // Côté gauche-devant
        (1, 1),   // Côté droit-devant
        (-1, 0),  // Côté gauche
        (1, 0),   // Côté droit
        (0, -1),  // Derrière
        (-2, 0),  // Plus loin côté gauche
    ];

    for (dx, dy) in offsets {
        let new_col = col as i32 + dx;
        let new_row = row as i32 + dy;

        if new_col < 0 || new_row < 0
            || new_col >= GRID_COLS as i32
            || new_row >= GRID_ROWS as i32 {
            continue;
        }

        let new_col = new_col as usize;
        let new_row = new_row as usize;

        // Vérifier que c'est dans la zone joueur (moitié haute)
        if new_row >= GRID_ROWS / 2 {
            continue;
        }

        if let Some(cell) = grid.get_cell(new_col, new_row) {
            if matches!(cell.content, CellContent::Empty | CellContent::Path | CellContent::SpawnPoint) {
                return (new_col, new_row);
            }
        }
    }

    // Fallback: retourner la position originale
    (col, row)
}

/* ===================== Troop Systems ===================== */

fn spawn_troop_system(
    mut commands: Commands,
    mut event_reader: EventReader<PlayCardEvent>,
    asset_server: Res<AssetServer>,
    mut elixir_query: Query<&mut crate::components::elixir::ElixirBar>,
    grid: Res<ArenaGrid>,
) {
    let cards = CardData::get_test_cards();

    for event in event_reader.read() {
        let card_data = &cards[event.card_id];

        // Check if player has enough elixir
        if let Ok(mut elixir) = elixir_query.get_single_mut() {
            if elixir.current < card_data.cost {
                // Not enough elixir, skip this card
                continue;
            }
            // Consume elixir
            elixir.current -= card_data.cost;
        } else {
            // No elixir bar found, skip
            continue;
        }

        // Déterminer le côté de la troupe en fonction de la position de spawn
        // Si spawn dans la moitié haute (row < 44), c'est le joueur
        let side = if let Some((_, row)) = grid.screen_to_grid(event.position) {
            if row < GRID_ROWS / 2 {
                Side::Player  // Joueur en haut, va vers le bas
            } else {
                Side::Enemy   // Ennemi en bas, va vers le haut
            }
        } else {
            Side::Player
        };
        spawn_troop_entity(
            &mut commands,
            &asset_server,
            event.card_id,
            card_data.troop_id.as_str(),
            event.position,
            side,
        );
    }
}

fn enemy_spawn_system(
    time: Res<Time>,
    mut timer: ResMut<EnemySpawnTimer>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    grid: Res<ArenaGrid>,
    paused: Res<GamePaused>,
) {
    if paused.0 {
        return;
    }

    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    let troop_id = if fastrand::f32() < 0.6 { "soldier" } else { "dog" };
    let spawn_pos = find_enemy_spawn_position(&grid);
    spawn_troop_entity(
        &mut commands,
        &asset_server,
        999,
        troop_id,
        spawn_pos,
        Side::Enemy,
    );
}

fn find_enemy_spawn_position(grid: &ArenaGrid) -> Vec2 {
    let min_row = (GRID_ROWS / 2) + 3;
    let max_row = GRID_ROWS.saturating_sub(4);
    let mut attempts = 40;

    while attempts > 0 {
        let col = fastrand::usize(0..GRID_COLS);
        let row = if max_row > min_row {
            fastrand::usize(min_row..max_row)
        } else {
            min_row
        };

        if grid.is_walkable(col, row) {
            return grid.grid_to_screen(col, row);
        }

        attempts -= 1;
    }

    grid.grid_to_screen(GRID_COLS / 2, GRID_ROWS.saturating_sub(5))
}

fn spawn_troop_entity(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    troop_id_num: usize,
    troop_id: &str,
    position: Vec2,
    side: Side,
) {
    let total_frames = match troop_id {
        "soldier" => 32,
        "dog" => 18,
        _ => 18,
    };

    // Charger les frames pour walk_front (vers le bas) et walk_back (vers le haut)
    let mut frames_front = Vec::new();
    let mut frames_back = Vec::new();
    for frame_num in 1..=total_frames {
        let front_path = format!("troops/{}/walk_front/{:02}.png", troop_id, frame_num);
        let back_path = format!("troops/{}/walk_back/{:02}.png", troop_id, frame_num);
        frames_front.push(asset_server.load(front_path));
        frames_back.push(asset_server.load(back_path));
    }

    // Choisir l'animation selon le côté
    let (initial_direction, first_frame) = match side {
        Side::Player => (AnimationDirection::Front, frames_front[0].clone()),  // Joueur va vers le bas
        Side::Enemy => (AnimationDirection::Back, frames_back[0].clone()),     // Ennemi va vers le haut
    };

    // Direction de mouvement
    let move_direction = match side {
        Side::Player => Vec2::new(0.0, -1.0),  // Vers le bas
        Side::Enemy => Vec2::new(0.0, 1.0),   // Vers le haut
    };

    // Couleur de la barre de vie selon le côté
    let health_bar_color = match side {
        Side::Player => Color::srgba(0.2, 0.6, 1.0, 1.0),  // Bleu
        Side::Enemy => Color::srgba(0.9, 0.3, 0.3, 1.0),   // Rouge
    };

    // Stats de base (à remplacer par les vraies stats de la BDD)
    let (health, damage, range, attack_speed, movement_speed) = match troop_id {
        "soldier" => (720.0, 218.0, 6.0, 1.0, 50.0),
        "dog" => (300.0, 100.0, 3.0, 1.5, 80.0),
        _ => (500.0, 150.0, 5.0, 1.0, 50.0),
    };

    commands.spawn((
        Sprite {
            image: first_frame,
            custom_size: Some(Vec2::new(40.0, 40.0)),
            ..default()
        },
        Transform::from_xyz(position.x, position.y, 10.0),
        Troop {
            id: troop_id_num,
            health,
            max_health: health,
            side,
            range,
            damage,
            attack_speed,
            target_preference: TargetPreference::Ground,
            movement_speed,
        },
        TroopMovement {
            direction: move_direction,
            path: Vec::new(),
            current_path_index: 0,
        },
        TroopAnimation {
            timer: Timer::from_seconds(0.08, TimerMode::Repeating),
            current_frame: 0,
            frames_front,
            frames_back,
            current_direction: initial_direction,
        },
        CurrentTarget(None),
        AttackTimer(Timer::from_seconds(1.0 / attack_speed, TimerMode::Repeating)),
        ArenaScreen,
    ))
    .with_children(|parent| {
        // Background bar (full width)
        parent.spawn((
            Sprite {
                color: Color::srgba(0.15, 0.15, 0.15, 1.0),
                custom_size: Some(Vec2::new(HEALTH_BAR_WIDTH, HEALTH_BAR_HEIGHT)),
                ..Default::default()
            },
            Transform::from_xyz(0.0, HEALTH_BAR_Y_OFFSET, 1.0),
            Visibility::Visible,
            HealthBarBg,
        ));

        // Foreground bar (scaled with health) - couleur selon le côté
        parent.spawn((
            Sprite {
                color: health_bar_color,
                custom_size: Some(Vec2::new(HEALTH_BAR_WIDTH, HEALTH_BAR_HEIGHT)),
                ..Default::default()
            },
            Transform::from_xyz(0.0, HEALTH_BAR_Y_OFFSET, 2.0),
            Visibility::Visible,
            HealthBarFg,
        ));
    });
}

fn troop_movement_system(
    time: Res<Time>,
    mut troop_query: Query<(
        &Troop,
        &mut TroopMovement,
        &mut Transform,
        &mut TroopAnimation,
        &CurrentTarget,
    ), Without<DeathTimer>>,
    tower_query: Query<&Tower, Without<DeathTimer>>,
    troop_pos_query: Query<&GlobalTransform, (With<Troop>, Without<DeathTimer>)>,
    tower_pos_query: Query<&GlobalTransform, (With<Tower>, Without<DeathTimer>)>,
    paused: Res<GamePaused>,
    grid: Res<ArenaGrid>,
) {
    if paused.0 {
        return;
    }

    for (troop, mut movement, mut transform, mut animation, current_target) in troop_query.iter_mut() {
        // Si la troupe a une cible et est à portée (troupe ou tour), ne pas bouger
        if let Some(target_entity) = current_target.0 {
            let attack_range = troop.range * 10.0;
            // Priorité : cible troupe ennemie
            if let Ok(target_transform) = troop_pos_query.get(target_entity) {
                let target_pos = Vec2::new(
                    target_transform.translation().x,
                    target_transform.translation().y,
                );
                let distance = (Vec2::new(transform.translation.x, transform.translation.y) - target_pos)
                    .length();

                if distance <= attack_range {
                    // À portée, s'arrêter pour combattre
                    continue;
                }
            } else if let Ok(tower_transform) = tower_pos_query.get(target_entity) {
                let target_pos = Vec2::new(
                    tower_transform.translation().x,
                    tower_transform.translation().y,
                );
                let distance = (Vec2::new(transform.translation.x, transform.translation.y) - target_pos)
                    .length();

                if distance <= attack_range {
                    // À portée, s'arrêter pour attaquer la tour
                    continue;
                }
            }
        }

        let current_pos = Vec2::new(transform.translation.x, transform.translation.y);

        // Si pas de chemin ou chemin terminé, calculer un nouveau chemin vers la tour ennemie
        if movement.path.is_empty() || movement.current_path_index >= movement.path.len() {
            if let Some((start_col, start_row)) = grid.screen_to_grid(current_pos) {
                // Déterminer la tour cible selon le côté
                let (tower_col, tower_row) = match troop.side {
                    Side::Player => {
                        // Joueur cible les tours ennemies (en bas)
                        let mut left_alive = false;
                        let mut right_alive = false;
                        for tower in tower_query.iter() {
                            if tower.side != Side::Enemy || tower.health <= 0.0 {
                                continue;
                            }
                            if tower.grid_col == ENEMY_LEFT_TOWER_COL && tower.grid_row == ENEMY_LEFT_TOWER_ROW {
                                left_alive = true;
                            }
                            if tower.grid_col == ENEMY_RIGHT_TOWER_COL && tower.grid_row == ENEMY_RIGHT_TOWER_ROW {
                                right_alive = true;
                            }
                        }

                        match (left_alive, right_alive) {
                            (true, true) => {
                                let left_dist = ((start_col as i32 - ENEMY_LEFT_TOWER_COL as i32).abs()
                                    + (start_row as i32 - ENEMY_LEFT_TOWER_ROW as i32).abs()) as usize;
                                let right_dist = ((start_col as i32 - ENEMY_RIGHT_TOWER_COL as i32).abs()
                                    + (start_row as i32 - ENEMY_RIGHT_TOWER_ROW as i32).abs()) as usize;
                                if left_dist < right_dist {
                                    (ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW)
                                } else {
                                    (ENEMY_RIGHT_TOWER_COL, ENEMY_RIGHT_TOWER_ROW)
                                }
                            }
                            (true, false) => (ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW),
                            (false, true) => (ENEMY_RIGHT_TOWER_COL, ENEMY_RIGHT_TOWER_ROW),
                            (false, false) => (ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW),
                        }
                    }
                    Side::Enemy => {
                        // Ennemi cible les tours du joueur (en haut)
                        let mut left_alive = false;
                        let mut right_alive = false;
                        for tower in tower_query.iter() {
                            if tower.side != Side::Player || tower.health <= 0.0 {
                                continue;
                            }
                            if tower.grid_col == PLAYER_LEFT_TOWER_COL && tower.grid_row == PLAYER_LEFT_TOWER_ROW {
                                left_alive = true;
                            }
                            if tower.grid_col == PLAYER_RIGHT_TOWER_COL && tower.grid_row == PLAYER_RIGHT_TOWER_ROW {
                                right_alive = true;
                            }
                        }

                        match (left_alive, right_alive) {
                            (true, true) => {
                                let left_dist = ((start_col as i32 - PLAYER_LEFT_TOWER_COL as i32).abs()
                                    + (start_row as i32 - PLAYER_LEFT_TOWER_ROW as i32).abs()) as usize;
                                let right_dist = ((start_col as i32 - PLAYER_RIGHT_TOWER_COL as i32).abs()
                                    + (start_row as i32 - PLAYER_RIGHT_TOWER_ROW as i32).abs()) as usize;
                                if left_dist < right_dist {
                                    (PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW)
                                } else {
                                    (PLAYER_RIGHT_TOWER_COL, PLAYER_RIGHT_TOWER_ROW)
                                }
                            }
                            (true, false) => (PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW),
                            (false, true) => (PLAYER_RIGHT_TOWER_COL, PLAYER_RIGHT_TOWER_ROW),
                            (false, false) => (PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW),
                        }
                    }
                };

                let (target_col, target_row) = grid.find_attack_cell((tower_col, tower_row), troop.side);

                movement.path = grid.find_path((start_col, start_row), (target_col, target_row));
                movement.current_path_index = 0;
            }
        }

        // Suivre le chemin
        if !movement.path.is_empty() && movement.current_path_index < movement.path.len() {
            let next_waypoint = movement.path[movement.current_path_index];
            let target_pos = grid.grid_to_screen(next_waypoint.0, next_waypoint.1);

            let direction = (target_pos - current_pos).normalize_or_zero();
            movement.direction = direction;

            // Mettre à jour l'animation selon la direction
            if direction.y.abs() > direction.x.abs() {
                // Mouvement principalement vertical
                if direction.y < 0.0 {
                    animation.current_direction = AnimationDirection::Front;  // Vers le bas
                } else {
                    animation.current_direction = AnimationDirection::Back;   // Vers le haut
                }
            }

            // Calculer la nouvelle position
            let new_x = transform.translation.x + direction.x * troop.movement_speed * time.delta_secs();
            let new_y = transform.translation.y + direction.y * troop.movement_speed * time.delta_secs();
            let new_pos = Vec2::new(new_x, new_y);

            // Vérifier si on peut se déplacer
            if let Some((new_col, new_row)) = grid.screen_to_grid(new_pos) {
                if grid.is_walkable(new_col, new_row)
                    || grid.get_cell(new_col, new_row).map(|c| c.content) == Some(CellContent::Tower) {
                    transform.translation.x = new_x;
                    transform.translation.y = new_y;

                    // Vérifier si on a atteint le waypoint
                    let dist_to_waypoint = (target_pos - new_pos).length();
                    if dist_to_waypoint < grid.cell_width {
                        movement.current_path_index += 1;
                    }
                }
            }
        }
    }

}

fn troop_animation_system(
    time: Res<Time>,
    mut troop_query: Query<(&mut TroopAnimation, &mut Sprite), Without<DeathTimer>>,
    paused: Res<GamePaused>,
) {
    if paused.0 {
        return;
    }

    for (mut animation, mut sprite) in troop_query.iter_mut() {
        animation.timer.tick(time.delta());

        if animation.timer.just_finished() {
            // Sélectionner les frames selon la direction et calculer le frame
            let (frame_count, new_frame_image) = match animation.current_direction {
                AnimationDirection::Front | AnimationDirection::Left | AnimationDirection::Right => {
                    let frames = &animation.frames_front;
                    if frames.is_empty() {
                        continue;
                    }
                    let next_frame = (animation.current_frame + 1) % frames.len();
                    (next_frame, frames[next_frame].clone())
                }
                AnimationDirection::Back => {
                    let frames = &animation.frames_back;
                    if frames.is_empty() {
                        continue;
                    }
                    let next_frame = (animation.current_frame + 1) % frames.len();
                    (next_frame, frames[next_frame].clone())
                }
            };

            animation.current_frame = frame_count;
            sprite.image = new_frame_image;
        }
    }
}

/// Met à jour la taille de la barre de vie (foreground) en fonction de la vie actuelle
fn update_health_bars_system(
    troop_query: Query<(&Troop, &Children), With<Troop>>,
    mut fg_query: Query<(&mut Sprite, &mut Transform), With<HealthBarFg>>,
) {
    for (troop, children) in troop_query.iter() {
        let pct = if troop.max_health > 0.0 {
            (troop.health / troop.max_health).clamp(0.0, 1.0)
        } else {
            0.0
        };

        for &child in children.iter() {
            if let Ok((mut sprite, mut transform)) = fg_query.get_mut(child) {
                let full_width = HEALTH_BAR_WIDTH;
                let height = HEALTH_BAR_HEIGHT;
                let new_width = full_width * pct;
                sprite.custom_size = Some(Vec2::new(new_width, height));

                // Anchor the left edge by shifting the sprite's center as it shrinks
                // so the visual shrink appears from right to left.
                let offset_x = -((full_width - new_width) / 2.0);
                transform.translation.x = offset_x;
            }
        }
    }
}

/// Détecte les troupes dont la vie est à zéro et démarre leur timer de mort
fn handle_deaths_system(
    mut commands: Commands,
    query: Query<(Entity, &Troop, Option<&DeathTimer>)>,
) {
    for (entity, troop, death_opt) in query.iter() {
        if troop.health <= 0.0 && death_opt.is_none() {
            // Ajouter DeathTimer et stopper le mouvement
            commands.entity(entity).insert(DeathTimer(Timer::from_seconds(0.6, TimerMode::Once)));
            commands.entity(entity).remove::<TroopMovement>();
        }
    }
}

/// Traite le fade-out et le despawn après la mort
fn process_death_timer_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut DeathTimer, &mut Sprite), With<Troop>>,
) {
    for (entity, mut death_timer, mut sprite) in query.iter_mut() {
        death_timer.0.tick(time.delta());

        // Ratio d'achèvement [0..1]
        let ratio = if death_timer.0.duration().as_secs_f32() > 0.0 {
            (death_timer.0.elapsed().as_secs_f32() / death_timer.0.duration().as_secs_f32()).clamp(0.0, 1.0)
        } else {
            1.0
        };

        let alpha = 1.0 - ratio;
    // Use white with varying alpha for fade-out (keeps it simple)
    sprite.color = Color::srgba(1.0, 1.0, 1.0, alpha);

        if death_timer.0.finished() {
            commands.entity(entity).despawn_recursive();
        }
    }
}

/* ===================== Damage Text Systems ===================== */

/// Spawne les textes de dégâts flottants
fn spawn_damage_text_system(
    mut commands: Commands,
    mut damage_events: EventReader<DamageEvent>,
) {
    for event in damage_events.read() {
        let damage_int = event.damage as i32;
        let text_content = format!("-{}", damage_int);

        commands.spawn((
            Text2d::new(text_content),
            TextFont {
                font_size: 18.0,
                ..default()
            },
            TextColor(Color::srgba(1.0, 0.3, 0.3, 1.0)),
            Transform::from_xyz(event.position.x, event.position.y + 25.0, 20.0),
            DamageText {
                timer: Timer::from_seconds(0.8, TimerMode::Once),
                initial_y: event.position.y + 25.0,
            },
            ArenaScreen,
        ));
    }
}

/// Anime les textes de dégâts (monte et fade out)
fn damage_text_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut DamageText, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut damage_text, mut transform, mut text_color) in query.iter_mut() {
        damage_text.timer.tick(time.delta());

        // Calculer le ratio d'avancement [0..1]
        let ratio = if damage_text.timer.duration().as_secs_f32() > 0.0 {
            (damage_text.timer.elapsed().as_secs_f32() / damage_text.timer.duration().as_secs_f32()).clamp(0.0, 1.0)
        } else {
            1.0
        };

        // Monter le texte (30 pixels sur la durée)
        transform.translation.y = damage_text.initial_y + ratio * 30.0;

        // Fade out
        let alpha = 1.0 - ratio;
        text_color.0 = Color::srgba(1.0, 0.3, 0.3, alpha);

        // Despawn quand terminé
        if damage_text.timer.finished() {
            commands.entity(entity).despawn_recursive();
        }
    }
}

/* ===================== Cleanup ===================== */

fn cleanup_arena(
    mut commands: Commands,
    query: Query<Entity, With<ArenaScreen>>,
    music_query: Query<Entity, With<BattleMusic>>,
) {
    // Arrêter la musique de combat
    for entity in &music_query {
        commands.entity(entity).despawn();
    }
    // Nettoyer les entités de l'arène
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}
