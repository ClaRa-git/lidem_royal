use super::AppState;
use super::end_game::EndGameData;
use bevy::prelude::*;
use bevy::audio::PlaybackSettings;
use bevy::tasks::AsyncComputeTaskPool;
use crate::ui::timer::CombatManager;
use crate::client::game_data::GameData;
use crate::client::network::Card;
use std::collections::VecDeque;

// <<< ajouté : déclaration minimale du plugin
pub struct ArenaPlugin;
 
/* ===================== Components ===================== */

use crate::components::{
    deck_battle::{setup_deck_ui, deck_cooldown_system, setup_elixir_bar, bind_overlays_to_cards, CardData},
    elixir::elixir_regen_system,
    card::DeckCard,
};
use crate::client::network::AbandonGameRequest;
use crate::client::get_runtime; // already present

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

// Tower constants
const TOWER_HEALTH: f32 = 3000.0;
// Rayon d'obstacle autour des tours pour le pathfinding (en cellules)
const TOWER_OBSTACLE_RADIUS: i32 = 2;

// Default troop stats (fallbacks)
const DEFAULT_TROOP_HEALTH: f32 = 500.0;
const DEFAULT_TROOP_DAMAGE: f32 = 150.0;
const DEFAULT_TROOP_RANGE: f32 = 5.0;
const DEFAULT_TROOP_ATTACK_SPEED: f32 = 1.0;
const DEFAULT_TROOP_MOVEMENT_SPEED: f32 = 50.0;
const MOVEMENT_SPEED_SCALE: f32 = 50.0; // convert DB units to pixels/sec
const MIN_ATTACK_SPEED: f32 = 0.2;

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

    /// Libère une zone carrée autour d'une tour détruite
    fn clear_tower_area(&mut self, center_col: usize, center_row: usize) {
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
            < (col as i32 - bridge_right_center as i32).abs() {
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

fn find_end_goal(grid: &ArenaGrid, side: Side, preferred_col: usize) -> (usize, usize) {
    let end_row = match side {
        Side::Player => GRID_ROWS.saturating_sub(1),
        Side::Enemy => 0,
    };

    let center_col = GRID_COLS / 2;
    let mut rows_to_check = vec![end_row];
    for i in 1..=6 {
        if side == Side::Player {
            if end_row >= i {
                rows_to_check.push(end_row - i);
            }
        } else {
            let row = end_row + i;
            if row < GRID_ROWS {
                rows_to_check.push(row);
            }
        }
    }

    for row in rows_to_check {
        for offset in 0..GRID_COLS {
            let left = center_col as i32 - offset as i32;
            let right = center_col as i32 + offset as i32;

            if left >= 0 {
                let col = left as usize;
                if grid.is_walkable(col, row) {
                    return (col, row);
                }
            }

            if right < GRID_COLS as i32 {
                let col = right as usize;
                if grid.is_walkable(col, row) {
                    return (col, row);
                }
            }
        }
    }

    (preferred_col.min(GRID_COLS - 1), end_row)
}

/// Calcule un chemin intelligent qui passe par le pont le plus proche si nécessaire
fn find_smart_path(grid: &ArenaGrid, start: (usize, usize), goal: (usize, usize), side: Side) -> Vec<(usize, usize)> {
    let (start_col, start_row) = start;
    let (goal_col, goal_row) = goal;

    // Vérifier si on doit traverser la rivière
    let needs_bridge = match side {
        Side::Player => start_row < RIVER_ROW && goal_row > RIVER_ROW,
        Side::Enemy => start_row > RIVER_ROW && goal_row < RIVER_ROW,
    };

    if !needs_bridge {
        // Pas besoin de pont, chemin direct
        return grid.find_path(start, goal);
    }

    // Trouver le pont le plus proche
    let bridge_left_center = (BRIDGE_LEFT_COL_START + BRIDGE_LEFT_COL_END) / 2;
    let bridge_right_center = (BRIDGE_RIGHT_COL_START + BRIDGE_RIGHT_COL_END) / 2;

    let dist_to_left = (start_col as i32 - bridge_left_center as i32).abs();
    let dist_to_right = (start_col as i32 - bridge_right_center as i32).abs();

    let bridge_col = if dist_to_left <= dist_to_right {
        bridge_left_center
    } else {
        bridge_right_center
    };

    // Point d'entrée du pont (côté départ)
    let bridge_entry_row = match side {
        Side::Player => RIVER_ROW - 2,  // Juste avant la rivière
        Side::Enemy => RIVER_ROW + 2,   // Juste après la rivière
    };

    // Point de sortie du pont (côté arrivée)
    let bridge_exit_row = match side {
        Side::Player => RIVER_ROW + 2,  // Juste après la rivière
        Side::Enemy => RIVER_ROW - 2,   // Juste avant la rivière
    };

    // Chemin en 3 parties: start -> entrée pont -> sortie pont -> goal
    let mut full_path = Vec::new();

    // Partie 1: Du départ à l'entrée du pont
    let path_to_bridge = grid.find_path(start, (bridge_col, bridge_entry_row));
    for point in path_to_bridge.iter() {
        if full_path.last() != Some(point) {
            full_path.push(*point);
        }
    }

    // Partie 2: Traverser le pont
    let path_through_bridge = grid.find_path((bridge_col, bridge_entry_row), (bridge_col, bridge_exit_row));
    for point in path_through_bridge.iter().skip(1) {
        if full_path.last() != Some(point) {
            full_path.push(*point);
        }
    }

    // Partie 3: De la sortie du pont à la destination
    let path_to_goal = grid.find_path((bridge_col, bridge_exit_row), goal);
    for point in path_to_goal.iter().skip(1) {
        if full_path.last() != Some(point) {
            full_path.push(*point);
        }
    }

    if full_path.is_empty() {
        return grid.find_path(start, goal);
    }

    full_path
}

fn find_nearest_walkable(grid: &ArenaGrid, start_col: usize, start_row: usize) -> Option<(usize, usize)> {
    let mut queue: VecDeque<(i32, i32)> = VecDeque::new();
    let mut visited = vec![vec![false; GRID_COLS]; GRID_ROWS];

    queue.push_back((start_col as i32, start_row as i32));

    while let Some((c, r)) = queue.pop_front() {
        if c < 0 || r < 0 || c >= GRID_COLS as i32 || r >= GRID_ROWS as i32 {
            continue;
        }
        if visited[r as usize][c as usize] {
            continue;
        }
        visited[r as usize][c as usize] = true;

        let col = c as usize;
        let row = r as usize;

        if grid.is_walkable(col, row) {
            return Some((col, row));
        }

        queue.push_back((c, r + 1));
        queue.push_back((c, r - 1));
        queue.push_back((c + 1, r));
        queue.push_back((c - 1, r));
    }

    None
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
    last_repath: f32,
    stuck_time: f32,
    last_pos: Vec2,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TroopKind {
    Soldier,
    Dog,
    Unknown,
}

#[derive(Component)]
struct TroopAnimation {
    timer: Timer,
    current_frame: usize,
    current_direction: AnimationDirection,
    kind: TroopKind,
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
    side: Side,  // Côté qui pose la carte (Player ou Enemy)
}

// Event for damage display
#[derive(Event)]
struct DamageEvent {
    position: Vec2,
    damage: f32,
}

struct ResolvedCardStats {
    troop_id: String,
    elixir_cost: f32,
    health: f32,
    damage: f32,
    range: f32,
    attack_speed: f32,
    movement_speed: f32,
}

fn resolve_troop_id_from_card(card: &Card) -> Option<String> {
    let label = card.label.to_lowercase();
    if label.contains("soldat") || label.contains("soldier") {
        return Some("soldier".to_string());
    }
    if label.contains("chien") || label.contains("dog") {
        return Some("dog".to_string());
    }

    if let Some(path) = &card.icon_path {
        let path_lc = path.to_lowercase();
        if path_lc.contains("soldat") || path_lc.contains("soldier") {
            return Some("soldier".to_string());
        }
        if path_lc.contains("chien") || path_lc.contains("dog") {
            return Some("dog".to_string());
        }
    }

    None
}

fn fallback_card_stats(card_id: usize) -> ResolvedCardStats {
    let cards = CardData::get_test_cards();
    let fallback = cards.get(card_id);
    let troop_id = fallback
        .map(|c| c.troop_id.clone())
        .unwrap_or_else(|| "soldier".to_string());
    let elixir_cost = fallback.map(|c| c.cost).unwrap_or(1.0);

    ResolvedCardStats {
        troop_id,
        elixir_cost,
        health: DEFAULT_TROOP_HEALTH,
        damage: DEFAULT_TROOP_DAMAGE,
        range: DEFAULT_TROOP_RANGE,
        attack_speed: DEFAULT_TROOP_ATTACK_SPEED,
        movement_speed: DEFAULT_TROOP_MOVEMENT_SPEED,
    }
}

fn resolve_card_stats(card_id: usize, game_data: &GameData) -> ResolvedCardStats {
    if game_data.is_loaded() {
        if let Some(card) = game_data.cache().get_card(card_id as i64) {
            return build_stats_from_card(card, card_id);
        }

        if let Some(fallback) = CardData::get_test_cards().get(card_id) {
            let wanted = fallback.name.to_lowercase();
            if let Some(card) = game_data
                .cache()
                .get_all_cards()
                .iter()
                .find(|c| c.label.to_lowercase() == wanted)
            {
                return build_stats_from_card(card, card_id);
            }
        }
    }

    fallback_card_stats(card_id)
}

fn build_stats_from_card(card: &Card, card_id: usize) -> ResolvedCardStats {
    let level = card.level.max(1) as f32;
    let scale = 1.0 + 0.1 * (level - 1.0);

    let base_health = card.health.unwrap_or(DEFAULT_TROOP_HEALTH as i32) as f32;
    let base_damage = card.damage.unwrap_or(DEFAULT_TROOP_DAMAGE as i32) as f32;
    let base_range = card.range.unwrap_or(DEFAULT_TROOP_RANGE);
    let base_attack_speed = card.attack_speed.unwrap_or(DEFAULT_TROOP_ATTACK_SPEED).max(MIN_ATTACK_SPEED);
    let base_movement_speed = card
        .movement_speed
        .unwrap_or(DEFAULT_TROOP_MOVEMENT_SPEED / MOVEMENT_SPEED_SCALE)
        * MOVEMENT_SPEED_SCALE;

    let troop_id = resolve_troop_id_from_card(card)
        .unwrap_or_else(|| fallback_card_stats(card_id).troop_id);

    ResolvedCardStats {
        troop_id,
        elixir_cost: card.elixir_cost as f32,
        health: base_health * scale,
        damage: base_damage * scale,
        range: base_range,
        attack_speed: base_attack_speed,
        movement_speed: base_movement_speed,
    }
}

/* ===================== Resources ===================== */

#[derive(Resource, Default)]
struct GamePaused(bool);

#[derive(Resource, Default)]
struct QuitConfirmationOpen(bool);

/// Resource pour stocker l'ID de la partie en cours
#[derive(Resource, Default)]
pub struct CurrentGameId(pub Option<i64>);

#[derive(Resource, Default)]
struct TowerState {
    player_alive: usize,
    enemy_alive: usize,
    // Track destroyed enemy towers to extend deployment zone
    enemy_left_destroyed: bool,
    enemy_right_destroyed: bool,
    player_left_destroyed: bool,
    player_right_destroyed: bool,
}

/// Resource pour l'élixir de l'IA ennemie
#[derive(Resource)]
struct EnemyElixir {
    current: f32,
    max: f32,
    regen_rate: f32,
    spawn_cooldown: f32,  // Temps avant le prochain spawn possible
}

/// Cache pour les animations de troupes (évite de recharger à chaque spawn)
#[derive(Resource, Default)]
struct AnimationCache {
    soldier_front: Vec<Handle<Image>>,
    soldier_back: Vec<Handle<Image>>,
    dog_front: Vec<Handle<Image>>,
    dog_back: Vec<Handle<Image>>,
}

/// Limite maximale de troupes pour éviter les problèmes de mémoire
const MAX_TROOPS_PER_SIDE: usize = 20;

/// Marker for the score display UI
#[derive(Component)]
struct ScoreDisplay;

#[derive(Resource)]
struct BaseScore {
    player: u32,
    enemy: u32,
    limit: u32,
}

impl Default for BaseScore {
    fn default() -> Self {
        Self { player: 0, enemy: 0, limit: 5 }
    }
}

/// System to update the score display text when score changes
fn update_score_display_system(
    base_score: Res<BaseScore>,
    mut query: Query<&mut Text, With<ScoreDisplay>>,
) {
    if base_score.is_changed() {
        for mut text in query.iter_mut() {
            text.0 = format!("Vous: {}/{} | Ennemi: {}/{}",
                base_score.player, base_score.limit,
                base_score.enemy, base_score.limit);
        }
    }
}

/* ===================== Plugin ===================== */

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GamePaused>()
            .init_resource::<QuitConfirmationOpen>()
            .init_resource::<DragState>()
            .init_resource::<CurrentGameId>() // store current game id for abandon/pause calls
            .init_resource::<TowerState>()
            .init_resource::<BaseScore>()
            .insert_resource(EnemyElixir {
                current: 5.0,  // Commence avec 5 élixir
                max: 10.0,
                regen_rate: 1.0,  // 1 élixir par seconde
                spawn_cooldown: 0.0,
            })
            .init_resource::<AnimationCache>()
            .add_event::<PlayCardEvent>()
            .add_event::<DamageEvent>()
            .add_systems(OnEnter(AppState::Arena), (
                setup_camera,
                setup_arena,
                setup_deck_ui,
                bind_overlays_to_cards,
                setup_elixir_bar,
                init_animation_cache,
                create_new_game, // Nouveau système pour créer une partie
            ))
            .add_systems(
                Update,
                (
                    handle_button_clicks,
                    handle_quit_popup_buttons,
                    update_pause_icon,
                    elixir_regen_system,
                    handle_card_drag,
                    spawn_troop_system,
                    clear_invalid_targets_system,
                    troop_movement_system,
                    update_health_bars_system,
                    update_tower_health_bars_system,
                    deck_cooldown_system,
                ).run_if(in_state(AppState::Arena))
            )
            .add_systems(
                Update,
                (
                    troop_animation_system,
                    troop_targeting_system,
                    troop_attack_system,
                    spawn_damage_text_system,
                    damage_text_system,
                    handle_deaths_system,
                    handle_tower_deaths_system,
                    process_death_timer_system,
                    process_tower_death_timer_system,
                    update_score_display_system,
                    enemy_ai_system,
                ).run_if(in_state(AppState::Arena))
            )
            .add_systems(OnExit(AppState::Arena), cleanup_arena);
    }
}

/// Système pour créer une nouvelle partie au lancement de l'arène
fn create_new_game(
    mut current_game_id: ResMut<CurrentGameId>,
    logged_user: Res<super::LoggedUser>,
) {
    let user_id = logged_user.id; // LoggedUser.id is i64
    let token = logged_user.token.clone(); // LoggedUser.token is String

    let rt = get_runtime();
    // Bloquer brièvement ici pour récupérer l'ID et l'enregistrer dans la Resource
    match rt.block_on(crate::client::network::create_game(user_id, token)) {
        Ok(game_id) => {
            println!("✓ Nouvelle partie créée avec l'ID: {}", game_id);
            current_game_id.0 = Some(game_id);
        }
        Err(err) => {
            eprintln!("❌ Erreur lors de la création de la partie: {}", err);
        }
    }
}

/* ===================== Camera ===================== */

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, ArenaScreen));
}

/// Initialise le cache d'animations pour éviter de recharger les images à chaque spawn
fn init_animation_cache(
    mut cache: ResMut<AnimationCache>,
    asset_server: Res<AssetServer>,
) {
    // Charger les frames du soldat (32 frames)
    for frame_num in 1..=32 {
        cache.soldier_front.push(asset_server.load(format!("troops/soldier/walk_front/{:02}.png", frame_num)));
        cache.soldier_back.push(asset_server.load(format!("troops/soldier/walk_back/{:02}.png", frame_num)));
    }

    // Charger les frames du chien (18 frames)
    for frame_num in 1..=18 {
        cache.dog_front.push(asset_server.load(format!("troops/dog/walk_front/{:02}.png", frame_num)));
        cache.dog_back.push(asset_server.load(format!("troops/dog/walk_back/{:02}.png", frame_num)));
    }
}

/* ===================== Arena UI ===================== */

fn setup_arena(
     mut commands: Commands,
     asset_server: Res<AssetServer>,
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
    spawn_towers(&mut commands, &arena_grid, &asset_server);
    commands.insert_resource(TowerState {
        player_alive: 2,
        enemy_alive: 2,
        enemy_left_destroyed: false,
        enemy_right_destroyed: false,
        player_left_destroyed: false,
        player_right_destroyed: false,
    });
    commands.insert_resource(BaseScore {
        player: 0,
        enemy: 0,
        limit: 5,
    });

    // Score display en bas à gauche
    let font = asset_server.load("fonts/Bungee-Regular.ttf");
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            bottom: Val::Px(250.0),
            padding: UiRect::all(Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        ArenaScreen,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("Score: 0/5"),
            TextFont {
                font: font.clone(),
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::WHITE),
            ScoreDisplay,
        ));
    });

     // Musique de combat en boucle
     let music_handle = asset_server.load("sounds/music_battle.mp3");
     commands.spawn((
         AudioPlayer::new(music_handle),
         PlaybackSettings::LOOP,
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
    current_game_id: Res<CurrentGameId>,
    logged_user: Res<super::LoggedUser>,
) {
    let game_id = current_game_id.0.unwrap_or(1); // Utiliser 1 par défaut si pas d'ID
    let token = logged_user.token.clone(); // String, pas Option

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
            let token_clone = token.clone();

            let rt = get_runtime();
            rt.spawn(async move {
                // Persist pause state on server
                if let Err(err) = crate::client::network::pause_game(game_id, &token_clone, paused_state).await {
                    eprintln!("❌ Erreur pause persist: {}", err);
                }
            });
        }

        // Ouvrir la popup d'abandon
        if quit_opt.is_some() && !quit_popup.0 {
            paused.0 = true;
            timer_manager.active = false;
            quit_popup.0 = true;
            spawn_quit_popup(&mut commands, &asset_server);
        }
    }
}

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
    current_game_id: Res<CurrentGameId>,
    logged_user: Res<super::LoggedUser>,
) {
    let game_id = current_game_id.0.unwrap_or(1);
    let token = logged_user.token.clone(); // String, pas Option

    for (interaction, confirm, cancel) in &query {
        if *interaction != Interaction::Pressed {
            continue;
        }

        if confirm.is_some() {
            app_state.set(AppState::Home);
            // copy simple values out of Bevy resources so we don't move Res/borrowed data into the async
            let maybe_game_id = current_game_id.0; // Option<i64> is Copy
            let token_clone = token.clone();
            let rt = crate::client::get_runtime();
            rt.spawn(async move {
                if let Some(game_id) = maybe_game_id {
                    eprintln!("DEBUG client: calling abandon_game for id={}", game_id);
                    let payload = AbandonGameRequest {
                        opponent_id: None,
                        user_deck_id: None,
                        user_trophies_change: None,
                        opponent_trophies_change: None,
                        duration_seconds: None,
                        replay_data: None,
                    };
                    if let Err(err) = crate::client::network::abandon_game(game_id, &token_clone, payload).await {
                        eprintln!("❌ Erreur abandon: {}", err);
                    }
                } else {
                    eprintln!("DEBUG client: no current game id, aborting abandon call");
                }
            });
        }

        if cancel.is_some() {
            paused.0 = false;
            timer_manager.active = true;
        }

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

fn tower_sprite_size(grid: &ArenaGrid) -> f32 {
    let base = grid.cell_width.max(grid.cell_height) * 24.0;
    base.clamp(60.0, 120.0)
}

fn spawn_towers(commands: &mut Commands, grid: &ArenaGrid, asset_server: &Res<AssetServer>) {
    // Tours du joueur (bleu) - seulement 2 tours princesses
    spawn_single_tower(
        commands, grid, asset_server,
        PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW,
        Side::Player, TowerType::Princess, TowerPosition::Left,
    );
    spawn_single_tower(
        commands, grid, asset_server,
        PLAYER_RIGHT_TOWER_COL, PLAYER_RIGHT_TOWER_ROW,
        Side::Player, TowerType::Princess, TowerPosition::Right,
    );

    // Tours de l'ennemi (rouge) - seulement 2 tours princesses
    spawn_single_tower(
        commands, grid, asset_server,
        ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW,
        Side::Enemy, TowerType::Princess, TowerPosition::Left,
    );
    spawn_single_tower(
        commands, grid, asset_server,
        ENEMY_RIGHT_TOWER_COL, ENEMY_RIGHT_TOWER_ROW,
        Side::Enemy, TowerType::Princess, TowerPosition::Right,
    );
}

fn spawn_single_tower(
    commands: &mut Commands,
    grid: &ArenaGrid,
    asset_server: &Res<AssetServer>,
    col: usize,
    row: usize,
    side: Side,
    tower_type: TowerType,
    position: TowerPosition,
) {
    let mut pos = grid.grid_to_screen(col, row);

    // Appliquer l'offset X selon la position (gauche/droite)
    let offset_x = match position {
        TowerPosition::Left => -grid.cell_width * 0.8,
        TowerPosition::Right => grid.cell_width * 0.8,
    };
    pos.x += offset_x;

    // Appliquer l'offset Y selon le côté (joueur/ennemi)
    match side {
        Side::Player => {
            pos.y += grid.cell_height * 0.8;
        }
        Side::Enemy => {
            pos.y -= grid.cell_height * 0.8;
        }
    }

    let tower_image = match side {
        Side::Player => asset_server.load("images/towers/blue_tower.png"),
        Side::Enemy => asset_server.load("images/towers/red_tower.png"),
    };

    // Taille des tours adaptée à la grille
    let size = tower_sprite_size(grid);
    let health = TOWER_HEALTH;

    commands.spawn((
        Sprite {
            image: tower_image,
            custom_size: Some(Vec2::new(size, size)),
            color: Color::WHITE,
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
    mut tower_state: ResMut<TowerState>,
    mut grid: ResMut<ArenaGrid>,
    mut troop_query: Query<(&mut TroopMovement, &mut CurrentTarget), Without<DeathTimer>>,
    query: Query<(Entity, &Tower), Without<DeathTimer>>,
    asset_server: Res<AssetServer>,
) {
    for (entity, tower) in query.iter() {
        if tower.health <= 0.0 {
            grid.clear_tower_area(tower.grid_col, tower.grid_row);

            match tower.side {
                Side::Player => {
                    if tower_state.player_alive > 0 {
                        tower_state.player_alive -= 1;
                    }
                    // Track which player tower was destroyed
                    if tower.grid_col == PLAYER_LEFT_TOWER_COL && tower.grid_row == PLAYER_LEFT_TOWER_ROW {
                        tower_state.player_left_destroyed = true;
                    } else if tower.grid_col == PLAYER_RIGHT_TOWER_COL && tower.grid_row == PLAYER_RIGHT_TOWER_ROW {
                        tower_state.player_right_destroyed = true;
                    }
                }
                Side::Enemy => {
                    if tower_state.enemy_alive > 0 {
                        tower_state.enemy_alive -= 1;
                    }
                    // Track which enemy tower was destroyed - this extends player deployment zone
                    if tower.grid_col == ENEMY_LEFT_TOWER_COL && tower.grid_row == ENEMY_LEFT_TOWER_ROW {
                        tower_state.enemy_left_destroyed = true;
                    } else if tower.grid_col == ENEMY_RIGHT_TOWER_COL && tower.grid_row == ENEMY_RIGHT_TOWER_ROW {
                        tower_state.enemy_right_destroyed = true;
                    }
                }
            }

            for (mut movement, mut target) in troop_query.iter_mut() {
                movement.path.clear();
                movement.current_path_index = 0;
                target.0 = None;
            }
            // Joue le son d'explosion (Bevy >=0.11)
            commands.spawn((
                bevy::audio::AudioPlayer::new(asset_server.load("sounds/epic-cinematic-explosion-454857.mp3")),
                PlaybackSettings::DESPAWN,
            ));
            commands.entity(entity).insert(DeathTimer(Timer::from_seconds(0.8, TimerMode::Once)));
        }
    }
}

/* ===================== Targeting & Attack Systems ===================== */

/// Système de ciblage des troupes
/// Priorité : 1. Troupe ennemie la plus proche à portée 2. Tour ennemie la plus proche à portée
/// Si rien à portée, on laisse la troupe avancer (current_target = None)
fn troop_targeting_system(
    mut troop_query: Query<(Entity, &Troop, &Transform, &mut CurrentTarget), Without<DeathTimer>>,
    enemy_troops_query: Query<(Entity, &Troop, &Transform), Without<DeathTimer>>,
    tower_query: Query<(Entity, &Tower, &Transform), Without<DeathTimer>>,
    paused: Res<GamePaused>,
    grid: Res<ArenaGrid>,
) {
    if paused.0 {
        return;
    }

    for (troop_entity, troop, transform, mut current_target) in troop_query.iter_mut() {
        let troop_pos = Vec2::new(transform.translation.x, transform.translation.y);
        let attack_range = troop.range * grid.cell_width.max(grid.cell_height);

        // Chercher toutes les cibles potentielles et calculer leurs distances
        let mut troop_targets: Vec<(Entity, f32)> = Vec::new();
        let mut tower_targets: Vec<(Entity, f32)> = Vec::new();

        // Collecter toutes les troupes ennemies avec leur distance
        for (enemy_entity, enemy_troop, enemy_transform) in enemy_troops_query.iter() {
            if enemy_entity == troop_entity || enemy_troop.side == troop.side {
                continue;
            }

            let enemy_pos = Vec2::new(enemy_transform.translation.x, enemy_transform.translation.y);
            let distance = (troop_pos - enemy_pos).length();
            troop_targets.push((enemy_entity, distance));
        }

        // Collecter toutes les tours ennemies avec leur distance
        for (tower_entity, tower, tower_transform) in tower_query.iter() {
            if tower.side == troop.side {
                continue;
            }

            let tower_pos = Vec2::new(tower_transform.translation.x, tower_transform.translation.y);
            let distance = (troop_pos - tower_pos).length();
            tower_targets.push((tower_entity, distance));
        }

        // Trier par distance
        troop_targets.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        tower_targets.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        // Priorité selon TargetPreference
        let new_target = match troop.target_preference {
            TargetPreference::Buildings => {
                // Cibler les tours en priorité si à portée
                if let Some((tower_entity, dist)) = tower_targets.first() {
                    if *dist <= attack_range {
                        Some(*tower_entity)
                    } else if let Some((troop_entity, troop_dist)) = troop_targets.first() {
                        // Sinon, cibler une troupe si à portée
                        if *troop_dist <= attack_range {
                            Some(*troop_entity)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else if let Some((troop_entity, dist)) = troop_targets.first() {
                    if *dist <= attack_range {
                        Some(*troop_entity)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => {
                // Par défaut: cibler la cible la plus proche (troupe ou tour) à portée
                let closest_troop = troop_targets.first().filter(|(_, d)| *d <= attack_range);
                let closest_tower = tower_targets.first().filter(|(_, d)| *d <= attack_range);

                match (closest_troop, closest_tower) {
                    (Some((te, td)), Some((twe, twd))) => {
                        // Prendre la plus proche entre troupe et tour
                        if *td <= *twd {
                            Some(*te)
                        } else {
                            Some(*twe)
                        }
                    }
                    (Some((te, _)), None) => Some(*te),
                    (None, Some((twe, _))) => Some(*twe),
                    (None, None) => None,
                }
            }
        };

        current_target.0 = new_target;
        // Trier par distance
        troop_targets.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        tower_targets.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        // Priorité selon TargetPreference
        let new_target = match troop.target_preference {
            TargetPreference::Buildings => {
                // Cibler les tours en priorité si à portée
                if let Some((tower_entity, dist)) = tower_targets.first() {
                    if *dist <= attack_range {
                        Some(*tower_entity)
                    } else if let Some((troop_entity, troop_dist)) = troop_targets.first() {
                        // Sinon, cibler une troupe si à portée
                        if *troop_dist <= attack_range {
                            Some(*troop_entity)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else if let Some((troop_entity, dist)) = troop_targets.first() {
                    if *dist <= attack_range {
                        Some(*troop_entity)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => {
                // Par défaut: cibler la cible la plus proche (troupe ou tour) à portée
                let closest_troop = troop_targets.first().filter(|(_, d)| *d <= attack_range);
                let closest_tower = tower_targets.first().filter(|(_, d)| *d <= attack_range);

                match (closest_troop, closest_tower) {
                    (Some((te, td)), Some((twe, twd))) => {
                        // Prendre la plus proche entre troupe et tour
                        if *td <= *twd {
                            Some(*te)
                        } else {
                            Some(*twe)
                        }
                    }
                    (Some((te, _)), None) => Some(*te),
                    (None, Some((twe, _))) => Some(*twe),
                    (None, None) => None,
                }
            }
        };

        current_target.0 = new_target;
    }
}

/// Nettoie les cibles invalides (entités détruites ou en DeathTimer)
fn clear_invalid_targets_system(
    mut troop_query: Query<&mut CurrentTarget, Without<DeathTimer>>,
    live_troops: Query<(), (With<Troop>, Without<DeathTimer>)>,
    live_towers: Query<(), (With<Tower>, Without<DeathTimer>)>,
    paused: Res<GamePaused>,
) {
    if paused.0 {
        return;
    }

    for mut current_target in troop_query.iter_mut() {
        if let Some(target) = current_target.0 {
            let is_live = live_troops.get(target).is_ok() || live_towers.get(target).is_ok();
            if !is_live {
                current_target.0 = None;
            }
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
    game_data: Res<GameData>,
    mut event_writer: EventWriter<PlayCardEvent>,
    preview_query: Query<Entity, With<CardDragPreview>>,
    mut preview_transform_query: Query<&mut Transform, With<CardDragPreview>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    paused: Res<GamePaused>,
    tower_state: Res<TowerState>,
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
                let resolved = resolve_card_stats(drag_state.card_id, &game_data);
                let troop_id = resolved.troop_id.as_str();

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

            // Check if position is inside the grid AND in player zone
            if let Some((col, row)) = grid.screen_to_grid(world_pos) {
                // Vérifier si la position est dans la zone de déploiement valide
                if is_valid_deployment_zone(&grid, col, row, Side::Player, &tower_state) {
                    // Vérifier si on est sur une tour et trouver la position optimale
                    let spawn_pos = find_optimal_spawn_position(&grid, col, row);
                    let snapped_pos = grid.grid_to_screen(spawn_pos.0, spawn_pos.1);
                    event_writer.send(PlayCardEvent {
                        card_id: drag_state.card_id,
                        position: snapped_pos,
                        side: Side::Player,
                    });
                    // L'IA ennemie spawn maintenant via enemy_ai_system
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

/// Vérifie si une position est dans la zone de déploiement valide
fn is_valid_deployment_zone(grid: &ArenaGrid, col: usize, row: usize, side: Side, tower_state: &TowerState) -> bool {
    match side {
        Side::Player => {
            // Zone de base: moitié haute (row < 44)
            let base_zone = row < GRID_ROWS / 2;

            // Zone étendue si une tour ennemie est détruite
            let extended_zone = if tower_state.enemy_left_destroyed || tower_state.enemy_right_destroyed {
                // Peut déployer jusqu'à la ligne des tours ennemies (environ row 67)
                row < ENEMY_LEFT_TOWER_ROW + 5
            } else {
                false
            };

            base_zone || extended_zone
        }
        Side::Enemy => {
            // Zone de base: moitié basse (row >= 44)
            let base_zone = row >= GRID_ROWS / 2;

            // Zone étendue si une tour du joueur est détruite
            let extended_zone = if tower_state.player_left_destroyed || tower_state.player_right_destroyed {
                row > PLAYER_LEFT_TOWER_ROW - 5
            } else {
                false
            };

            base_zone || extended_zone
        }
    }
}

/// Spawne une troupe ennemie aléatoire et retourne le coût en élixir
fn spawn_enemy_troop(grid: &ArenaGrid, event_writer: &mut EventWriter<PlayCardEvent>) -> f32 {
    // Choisir aléatoirement entre soldat (id=1, coût 2) et chien (id=0, coût 1)
    let (card_id, cost) = if fastrand::bool() { (0, 1.0) } else { (1, 2.0) };

    // Choisir une position de spawn dans la zone ennemie (bas de la carte)
    let spawn_col = fastrand::usize(5..GRID_COLS - 5);
    let spawn_row = GRID_ROWS - 10 + fastrand::usize(0..5);  // Près du bas

    let spawn_pos = grid.grid_to_screen(spawn_col, spawn_row);

    event_writer.send(PlayCardEvent {
        card_id,
        position: spawn_pos,
        side: Side::Enemy,
    });

    cost
}

/// Système d'IA pour spawner les troupes ennemies basé sur leur élixir
fn enemy_ai_system(
    time: Res<Time>,
    grid: Res<ArenaGrid>,
    mut enemy_elixir: ResMut<EnemyElixir>,
    mut event_writer: EventWriter<PlayCardEvent>,
) {
    // Régénérer l'élixir
    enemy_elixir.current = (enemy_elixir.current + enemy_elixir.regen_rate * time.delta_secs())
        .min(enemy_elixir.max);

    // Décrémenter le cooldown
    if enemy_elixir.spawn_cooldown > 0.0 {
        enemy_elixir.spawn_cooldown -= time.delta_secs();
        return;
    }

    // Décider si on spawn une troupe (si assez d'élixir)
    // L'IA spawn quand elle a au moins 3 élixir et avec une probabilité aléatoire
    let min_elixir_to_spawn = 2.0;
    let spawn_probability = 0.02;  // 2% de chance par frame (~60fps = ~1.2 spawn/sec max)

    if enemy_elixir.current >= min_elixir_to_spawn && fastrand::f32() < spawn_probability {
        let cost = spawn_enemy_troop(&grid, &mut event_writer);
        enemy_elixir.current -= cost;
        enemy_elixir.spawn_cooldown = 1.5;  // 1.5 secondes minimum entre chaque spawn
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
    let mut candidates: Vec<(usize, usize, i32)> = Vec::new();
    let mut queue: VecDeque<(i32, i32, i32)> = VecDeque::new();
    let mut visited = vec![vec![false; GRID_COLS]; GRID_ROWS];
    let half_rows = GRID_ROWS as i32 / 2;

    queue.push_back((col as i32, row as i32, 0));

    while let Some((c, r, dist)) = queue.pop_front() {
        if c < 0 || r < 0 || c >= GRID_COLS as i32 || r >= GRID_ROWS as i32 {
            continue;
        }
        if visited[r as usize][c as usize] {
            continue;
        }
        visited[r as usize][c as usize] = true;

        // Zone joueur uniquement
        if r >= half_rows {
            continue;
        }

        if let Some(cell) = grid.get_cell(c as usize, r as usize) {
            if matches!(cell.content, CellContent::Empty | CellContent::Path | CellContent::SpawnPoint) {
                // Score: favorise devant (vers le bas) puis distance
                let forward_bias = (r - row as i32).max(0) * 5;
                let score = forward_bias - dist;
                candidates.push((c as usize, r as usize, score));
                if dist >= 3 {
                    break;
                }
            }
        }

        if dist < 4 {
            queue.push_back((c, r + 1, dist + 1));
            queue.push_back((c - 1, r, dist + 1));
            queue.push_back((c + 1, r, dist + 1));
            queue.push_back((c, r - 1, dist + 1));
        }
    }

    if let Some((best_col, best_row, _)) = candidates.into_iter().max_by_key(|c| c.2) {
        return (best_col, best_row);
    }

    // Fallback: retourner la position originale
    (col, row)
}

/* ===================== Troop Systems ===================== */

fn spawn_troop_system(
    mut commands: Commands,
    mut event_reader: EventReader<PlayCardEvent>,
    mut elixir_query: Query<&mut crate::components::elixir::ElixirBar>,
    grid: Res<ArenaGrid>,
    game_data: Res<GameData>,
    animation_cache: Res<AnimationCache>,
    existing_troops: Query<&Troop, Without<DeathTimer>>,
) {
    // Compter les troupes existantes par côté
    let mut player_count = 0;
    let mut enemy_count = 0;
    for troop in existing_troops.iter() {
        match troop.side {
            Side::Player => player_count += 1,
            Side::Enemy => enemy_count += 1,
        }
    }

    for event in event_reader.read() {
        // Vérifier la limite de troupes
        let current_count = match event.side {
            Side::Player => player_count,
            Side::Enemy => enemy_count,
        };
        if current_count >= MAX_TROOPS_PER_SIDE {
            continue; // Trop de troupes, ignorer le spawn
        }

        let resolved = resolve_card_stats(event.card_id, &game_data);

        // Ne vérifier/déduire l'élixir que pour les troupes du JOUEUR
        // Les troupes ennemies utilisent EnemyElixir via enemy_ai_system
        if event.side == Side::Player {
            if let Ok(mut elixir) = elixir_query.get_single_mut() {
                if elixir.current < resolved.elixir_cost {
                    // Not enough elixir, skip this card
                    continue;
                }
                // Consume elixir
                elixir.current -= resolved.elixir_cost;
            } else {
                // No elixir bar found, skip
                continue;
            }
        }

        let troop_id = resolved.troop_id.as_str();

        // Utiliser le côté spécifié dans l'event
        let side = event.side;

        // Déterminer le type de troupe pour réutiliser le cache d'animations sans cloner les frames
        let troop_kind = match troop_id {
            "soldier" => TroopKind::Soldier,
            "dog" => TroopKind::Dog,
            _ => TroopKind::Unknown,
        };

        // Incrémenter le compteur pour les prochains spawns dans cette frame
        match event.side {
            Side::Player => player_count += 1,
            Side::Enemy => enemy_count += 1,
        }

        // Choisir l'animation selon le côté
        let (front_frames, back_frames) = match troop_kind {
            TroopKind::Soldier => (&animation_cache.soldier_front, &animation_cache.soldier_back),
            TroopKind::Dog => (&animation_cache.dog_front, &animation_cache.dog_back),
            TroopKind::Unknown => (&animation_cache.dog_front, &animation_cache.dog_back),
        };

        let (initial_direction, first_frame) = match side {
            Side::Player => (AnimationDirection::Front, front_frames.get(0).cloned()),  // Joueur va vers le bas
            Side::Enemy => (AnimationDirection::Back, back_frames.get(0).cloned()),     // Ennemi va vers le haut
        };

        let Some(first_frame) = first_frame else {
            continue;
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

        let health = resolved.health;
        let damage = resolved.damage;
        let range = resolved.range;
        let attack_speed = resolved.attack_speed;
        let movement_speed = resolved.movement_speed;

        commands.spawn((
            Sprite {
                image: first_frame,
                custom_size: Some(Vec2::new(40.0, 40.0)),
                ..default()
            },
            Transform::from_xyz(event.position.x, event.position.y, 10.0),
            Troop {
                id: event.card_id,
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
                last_repath: 0.0,
                stuck_time: 0.0,
                last_pos: event.position,
            },
            TroopAnimation {
                timer: Timer::from_seconds(0.08, TimerMode::Repeating),
                current_frame: 0,
                current_direction: initial_direction,
                kind: troop_kind,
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
}

fn troop_movement_system(
    time: Res<Time>,
    mut commands: Commands,
    mut troop_query: Query<(
        Entity,
        &Troop,
        &mut TroopMovement,
        &mut Transform,
        &mut TroopAnimation,
        &CurrentTarget,
    ), Without<DeathTimer>>,
    tower_query: Query<(&Tower, &Transform), Without<Troop>>,
    paused: Res<GamePaused>,
    grid: Res<ArenaGrid>,
    tower_state: Res<TowerState>,
    mut base_score: ResMut<BaseScore>,
    mut end_game_data: ResMut<EndGameData>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if paused.0 {
        return;
    }

    // Collecter les positions et côtés de toutes les troupes AVANT la boucle mutable
    use std::collections::HashMap;
    let troop_data: HashMap<Entity, (Vec2, Side)> = troop_query
        .iter()
        .map(|(e, tr, _, t, _, _)| (e, (Vec2::new(t.translation.x, t.translation.y), tr.side)))
        .collect();

    for (troop_entity, troop, mut movement, mut transform, mut animation, current_target) in troop_query.iter_mut() {
        movement.last_repath += time.delta_secs();

        // Si la troupe a une cible et est à portée, ne pas bouger
        if let Some(target_entity) = current_target.0 {
            let attack_range = troop.range * grid.cell_width.max(grid.cell_height);
            let my_pos = Vec2::new(transform.translation.x, transform.translation.y);

            // Vérifier si c'est une tour à portée
            if let Ok((_, tower_transform)) = tower_query.get(target_entity) {
                let tower_pos = Vec2::new(tower_transform.translation.x, tower_transform.translation.y);
                let distance = (my_pos - tower_pos).length();

                if distance <= attack_range {
                    continue; // À portée de la tour, ne pas bouger
                }
            }

            // Vérifier si c'est une troupe ennemie à portée (utiliser les données collectées)
            if let Some(&(enemy_pos, _)) = troop_data.get(&target_entity) {
                let distance = (my_pos - enemy_pos).length();

                if distance <= attack_range {
                    continue; // À portée de la troupe ennemie, ne pas bouger
                }
            }
        }

        let current_pos = Vec2::new(transform.translation.x, transform.translation.y);

        // Zone d'aggro : chercher les ennemis proches (3x la portée d'attaque)
        let aggro_range = troop.range * grid.cell_width.max(grid.cell_height) * 3.0;
        let mut closest_enemy: Option<(Entity, Vec2, f32)> = None;

        for (&enemy_entity, &(enemy_pos, enemy_side)) in troop_data.iter() {
            // Ignorer soi-même et les alliés
            if enemy_entity == troop_entity || enemy_side == troop.side {
                continue;
            }

            let distance = (current_pos - enemy_pos).length();
            if distance <= aggro_range {
                if closest_enemy.is_none() || distance < closest_enemy.unwrap().2 {
                    closest_enemy = Some((enemy_entity, enemy_pos, distance));
                }
            }
        }

        // PRIORITÉ 1: Si un ennemi est dans la zone d'aggro, aller vers lui IMMÉDIATEMENT
        // (recalcule le chemin même si on en a déjà un)
        if let Some((_, enemy_pos, _)) = closest_enemy {
            if let Some((start_col, start_row)) = grid.screen_to_grid(current_pos) {
                let (start_col, start_row) = if grid.is_walkable(start_col, start_row) {
                    (start_col, start_row)
                } else {
                    find_nearest_walkable(&grid, start_col, start_row)
                        .unwrap_or((start_col, start_row))
                };
                if let Some((enemy_col, enemy_row)) = grid.screen_to_grid(enemy_pos) {
                    // Ne recalculer que si on n'a pas de chemin ou si le dernier repath date de plus de 0.3s
                    if movement.path.is_empty() || movement.last_repath > 0.3 {
                        movement.path = grid.find_path((start_col, start_row), (enemy_col, enemy_row));
                        movement.current_path_index = 0;
                        movement.last_repath = 0.0;
                    }
                }
            }
        }

        // PRIORITÉ 2: Si pas de chemin ou chemin terminé, calculer un chemin vers la tour
        if movement.path.is_empty() || movement.current_path_index >= movement.path.len() {
            if let Some((start_col, start_row)) = grid.screen_to_grid(current_pos) {
                let (start_col, start_row) = if grid.is_walkable(start_col, start_row) {
                    (start_col, start_row)
                } else {
                    find_nearest_walkable(&grid, start_col, start_row)
                        .unwrap_or((start_col, start_row))
                };

                // Aller vers la tour ennemie
                let enemy_towers_alive = match troop.side {
                    Side::Player => tower_state.enemy_alive > 0,
                    Side::Enemy => tower_state.player_alive > 0,
                };

                if !enemy_towers_alive {
                    let (goal_col, goal_row) = find_end_goal(&grid, troop.side, start_col);
                    movement.path = find_smart_path(&grid, (start_col, start_row), (goal_col, goal_row), troop.side);
                    movement.current_path_index = 0;
                } else {
                    // Déterminer la tour cible selon le côté (en vérifiant si elle est détruite)
                    let (tower_col, tower_row) = match troop.side {
                        Side::Player => {
                            // Joueur cible les tours ennemies (en bas)
                            let left_alive = !tower_state.enemy_left_destroyed;
                            let right_alive = !tower_state.enemy_right_destroyed;

                            let left_dist = ((start_col as i32 - ENEMY_LEFT_TOWER_COL as i32).abs()
                                + (start_row as i32 - ENEMY_LEFT_TOWER_ROW as i32).abs()) as usize;
                            let right_dist = ((start_col as i32 - ENEMY_RIGHT_TOWER_COL as i32).abs()
                                + (start_row as i32 - ENEMY_RIGHT_TOWER_ROW as i32).abs()) as usize;

                            match (left_alive, right_alive) {
                                (true, true) => {
                                    if left_dist < right_dist {
                                        (ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW)
                                    } else {
                                        (ENEMY_RIGHT_TOWER_COL, ENEMY_RIGHT_TOWER_ROW)
                                    }
                                }
                                (true, false) => (ENEMY_LEFT_TOWER_COL, ENEMY_LEFT_TOWER_ROW),
                                (false, true) => (ENEMY_RIGHT_TOWER_COL, ENEMY_RIGHT_TOWER_ROW),
                                (false, false) => {
                                    // Toutes détruites - aller vers le bout de la map
                                    let goal = find_end_goal(&grid, troop.side, start_col);
                                    goal
                                }
                            }
                        }
                        Side::Enemy => {
                            // Ennemi cible les tours du joueur (en haut)
                            let left_alive = !tower_state.player_left_destroyed;
                            let right_alive = !tower_state.player_right_destroyed;

                            let left_dist = ((start_col as i32 - PLAYER_LEFT_TOWER_COL as i32).abs()
                                + (start_row as i32 - PLAYER_LEFT_TOWER_ROW as i32).abs()) as usize;
                            let right_dist = ((start_col as i32 - PLAYER_RIGHT_TOWER_COL as i32).abs()
                                + (start_row as i32 - PLAYER_RIGHT_TOWER_ROW as i32).abs()) as usize;

                            match (left_alive, right_alive) {
                                (true, true) => {
                                    if left_dist < right_dist {
                                        (PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW)
                                    } else {
                                        (PLAYER_RIGHT_TOWER_COL, PLAYER_RIGHT_TOWER_ROW)
                                    }
                                }
                                (true, false) => (PLAYER_LEFT_TOWER_COL, PLAYER_LEFT_TOWER_ROW),
                                (false, true) => (PLAYER_RIGHT_TOWER_COL, PLAYER_RIGHT_TOWER_ROW),
                                (false, false) => {
                                    // Toutes détruites - aller vers le bout de la map
                                    let goal = find_end_goal(&grid, troop.side, start_col);
                                    goal
                                }
                            }
                        }
                    };

                    let (target_col, target_row) = grid.find_attack_cell((tower_col, tower_row), troop.side);

                    movement.path = find_smart_path(&grid, (start_col, start_row), (target_col, target_row), troop.side);
                    movement.current_path_index = 0;
                }
            }
        }

        // Suivre le chemin
        if !movement.path.is_empty() && movement.current_path_index < movement.path.len() {
            let next_waypoint = movement.path[movement.current_path_index];
            let target_pos = grid.grid_to_screen(next_waypoint.0, next_waypoint.1);

            let dist_to_waypoint_now = (target_pos - current_pos).length();
            let snap_distance = grid.cell_width.min(grid.cell_height) * 0.35;
            if dist_to_waypoint_now <= snap_distance {
                transform.translation.x = target_pos.x;
                transform.translation.y = target_pos.y;
                movement.current_path_index += 1;
                continue;
            }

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

            if let Some((cur_col, cur_row)) = grid.screen_to_grid(current_pos) {
                if !grid.is_walkable(cur_col, cur_row)
                    || grid.get_cell(cur_col, cur_row).map(|c| c.content) == Some(CellContent::Tower)
                {
                    if let Some((escape_col, escape_row)) = find_nearest_walkable(&grid, cur_col, cur_row) {
                        movement.path = grid.find_path((escape_col, escape_row), next_waypoint);
                        movement.current_path_index = 0;
                    }
                }
            }

            // Vérifier si on peut se déplacer
            if let Some((new_col, new_row)) = grid.screen_to_grid(new_pos) {
                if grid.is_walkable(new_col, new_row) {
                    transform.translation.x = new_x;
                    transform.translation.y = new_y;

                    // Vérifier si on a atteint le waypoint
                    let dist_to_waypoint = (target_pos - new_pos).length();
                    if dist_to_waypoint < grid.cell_width {
                        movement.current_path_index += 1;
                    }
                } else if let Some((target_col, target_row)) = grid.screen_to_grid(target_pos) {
                    if grid.is_walkable(target_col, target_row) {
                        transform.translation.x = target_pos.x;
                        transform.translation.y = target_pos.y;
                        movement.current_path_index += 1;
                    } else {
                        movement.path.clear();
                        movement.current_path_index = 0;
                    }
                }
            }
        }

        // Détection de blocage : si la troupe ne bouge presque pas, recalculer un chemin
        let moved_dist = (current_pos - movement.last_pos).length();
        if moved_dist < grid.cell_width * 0.05 {
            movement.stuck_time += time.delta_secs();
        } else {
            movement.stuck_time = 0.0;
            movement.last_pos = current_pos;
        }

        if movement.stuck_time > 0.35 && movement.last_repath > 0.3 {
            if let Some((start_col, start_row)) = grid.screen_to_grid(current_pos) {
                let (start_col, start_row) = if grid.is_walkable(start_col, start_row) {
                    (start_col, start_row)
                } else {
                    find_nearest_walkable(&grid, start_col, start_row)
                        .unwrap_or((start_col, start_row))
                };

                let enemy_towers_alive = match troop.side {
                    Side::Player => tower_state.enemy_alive > 0,
                    Side::Enemy => tower_state.player_alive > 0,
                };

                if !enemy_towers_alive {
                    let (goal_col, goal_row) = find_end_goal(&grid, troop.side, start_col);
                    movement.path = find_smart_path(&grid, (start_col, start_row), (goal_col, goal_row), troop.side);
                } else {
                    let (tower_col, tower_row) = match troop.side {
                        Side::Player => {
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
                        Side::Enemy => {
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
                    };

                    let (target_col, target_row) = grid.find_attack_cell((tower_col, tower_row), troop.side);
                    movement.path = find_smart_path(&grid, (start_col, start_row), (target_col, target_row), troop.side);
                }

                movement.current_path_index = 0;
                movement.last_repath = 0.0;
                movement.stuck_time = 0.0;
            }
        }

        if movement.stuck_time > 0.8 {
            if let Some((start_col, start_row)) = grid.screen_to_grid(current_pos) {
                if let Some((escape_col, escape_row)) = find_nearest_walkable(&grid, start_col, start_row) {
                    let escape_pos = grid.grid_to_screen(escape_col, escape_row);
                    transform.translation.x = escape_pos.x;
                    transform.translation.y = escape_pos.y;
                    movement.path.clear();
                    movement.current_path_index = 0;
                    movement.last_repath = 0.0;
                    movement.stuck_time = 0.0;
                    movement.last_pos = escape_pos;
                }
            }
        }

        // Score si la troupe atteint la base ennemie (après destruction des tours)
        if let Some((col, row)) = grid.screen_to_grid(Vec2::new(transform.translation.x, transform.translation.y)) {
            let enemy_towers_alive = match troop.side {
                Side::Player => tower_state.enemy_alive > 0,
                Side::Enemy => tower_state.player_alive > 0,
            };

            if !enemy_towers_alive {
                let reached_base = match troop.side {
                    Side::Player => row >= GRID_ROWS.saturating_sub(2),
                    Side::Enemy => row <= 1,
                };

                if reached_base {
                    match troop.side {
                        Side::Player => base_score.player += 1,
                        Side::Enemy => base_score.enemy += 1,
                    }

                    commands.entity(troop_entity).despawn_recursive();

                    if base_score.player >= base_score.limit {
                        end_game_data.is_victory = true;
                        next_state.set(AppState::EndGame);
                    } else if base_score.enemy >= base_score.limit {
                        end_game_data.is_victory = false;
                        next_state.set(AppState::EndGame);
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
    animation_cache: Res<AnimationCache>,
) {
    if paused.0 {
        return;
    }

    for (mut animation, mut sprite) in troop_query.iter_mut() {
        animation.timer.tick(time.delta());

        if animation.timer.just_finished() {
            let (front_frames, back_frames) = match animation.kind {
                TroopKind::Soldier => (&animation_cache.soldier_front, &animation_cache.soldier_back),
                TroopKind::Dog => (&animation_cache.dog_front, &animation_cache.dog_back),
                TroopKind::Unknown => (&animation_cache.dog_front, &animation_cache.dog_back),
            };

            // Sélectionner les frames selon la direction et calculer le frame
            let (frame_count, new_frame_image) = match animation.current_direction {
                AnimationDirection::Front | AnimationDirection::Left | AnimationDirection::Right => {
                    if front_frames.is_empty() {
                        continue;
                    }
                    let next_frame = (animation.current_frame + 1) % front_frames.len();
                    (next_frame, front_frames[next_frame].clone())
                }
                AnimationDirection::Back => {
                    if back_frames.is_empty() {
                        continue;
                    }
                    let next_frame = (animation.current_frame + 1) % back_frames.len();
                    (next_frame, back_frames[next_frame].clone())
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

/// Traite le fade-out et le despawn après la mort des tours
fn process_tower_death_timer_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut DeathTimer, &mut Sprite, &Transform), With<Tower>>,
) {
    for (entity, mut death_timer, mut sprite, transform) in query.iter_mut() {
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