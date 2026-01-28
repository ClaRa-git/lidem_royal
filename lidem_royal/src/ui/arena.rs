use super::AppState;
use bevy::prelude::*;

use crate::components::{
    deck_battle::{setup_deck_ui, deck_cooldown_system, setup_elixir_bar,CARD_IMAGES},
    card::DeckCard,
    elixir::elixir_regen_system,
    game::play_card_system,
};


// Constantes de la grille
pub const GRID_COLS: usize = 44;        // Nombre de colonnes
pub const GRID_ROWS: usize = 88;        // Nombre de lignes
const GRID_LINE_WIDTH: f32 = 1.0;       // Épaisseur des lignes de la grille
const GRID_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.5); // Couleur des lignes (blanc semi-transparent)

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
        // exemple : bande centrale interdite
        let middle_row = GRID_ROWS / 2;
        for col in 0..GRID_COLS {
            self.set_cell_content(col, middle_row, CellContent::Obstacle);
        }

        // ici tu remettras les cases de ponts en Path :
        // self.set_cell_content(col_pont, middle_row, CellContent::Path);
    }
}

#[derive(Component)]
struct ArenaScreen;

#[derive(Component)]
struct GridLine;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Arena), setup_camera)
            .add_systems(OnEnter(AppState::Arena), setup_arena)
            .add_systems(OnEnter(AppState::Arena), setup_grid.after(setup_arena))
            .add_systems(OnExit(AppState::Arena), cleanup_arena)
            .add_systems(OnEnter(AppState::Arena), (setup_deck_ui, setup_elixir_bar))
            .add_systems(Update, elixir_regen_system.run_if(in_state(AppState::Arena)))
            .add_systems(Update, deck_cooldown_system.run_if(in_state(AppState::Arena)))
            .add_systems(Update, play_card_system.run_if(in_state(AppState::Arena)));
    }
}

fn setup_camera(mut commands: Commands) {
    // Caméra 2D centrée sur l'arène
    commands.spawn((Camera2d, ArenaScreen));
}

fn setup_arena(mut commands: Commands, asset_server: Res<AssetServer>, windows: Query<&Window>) {
    let bg_handle = asset_server.load("images/icons/map1.png");

    // Récupérer la taille de la fenêtre
    let window = windows.single();
    let window_width = window.width();
    let window_height = window.height();

    // Créer la resource ArenaGrid
    let mut arena_grid = ArenaGrid::new(window_width, window_height);
    arena_grid.init_obstacles();
    commands.insert_resource(arena_grid);

    // Sprite background qui remplit toute la fenêtre
    commands.spawn((
        Sprite {
            image: bg_handle,
            custom_size: Some(Vec2::new(window_width, window_height)),
            color: Color::WHITE,
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        ArenaScreen,
    ));
}

/// Configure et dessine la grille sur l'arène
fn setup_grid(mut commands: Commands, grid: Res<ArenaGrid>) {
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
        // Centrer la ligne verticalement dans la zone de jeu
        let center_y = start_y - play_area_height / 2.0;
        commands.spawn((
            Sprite {
                color: GRID_COLOR,
                custom_size: Some(Vec2::new(GRID_LINE_WIDTH, play_area_height)),
                ..Default::default()
            },
            Transform::from_xyz(x, center_y, 1.0),
            ArenaScreen,
            GridLine,
        ));
    }

    // Dessiner les lignes horizontales (GRID_ROWS + 1 lignes)
    for row in 0..=GRID_ROWS {
        let y = start_y - (row as f32 * cell_height);
        // Centrer la ligne horizontalement dans la zone de jeu
        let center_x = start_x + play_area_width / 2.0;
        commands.spawn((
            Sprite {
                color: GRID_COLOR,
                custom_size: Some(Vec2::new(play_area_width, GRID_LINE_WIDTH)),
                ..Default::default()
            },
            Transform::from_xyz(center_x, y, 1.0),
            ArenaScreen,
            GridLine,
        ));
    }
}

fn cleanup_arena(mut commands: Commands, query: Query<Entity, With<ArenaScreen>>) {
    for ent in &query {
        commands.entity(ent).despawn_recursive();
    }
    commands.remove_resource::<ArenaGrid>();
}