use super::AppState;
use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;
use crate::ui::timer::CombatManager;

/* ===================== Components ===================== */

// Imports inutilisés - commentés pour éviter les warnings
// use crate::components::{
//     deck_battle::{setup_deck_ui, setup_elixir_bar},
//     elixir::elixir_regen_system,
//     game::play_card_system,
// };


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
            .add_systems(OnEnter(AppState::Arena), (setup_camera, setup_arena))
            .add_systems(
                Update,
                (
                    handle_button_clicks,
                    handle_quit_popup_buttons,
                    update_pause_icon,
                ).run_if(in_state(AppState::Arena))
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
     windows: Query<&Window>,
 ) {
     let window = windows.single();
     let window_width = window.width();
     let window_height = window.height();
 
     // Construire la grille localement, l'utiliser pour créer l'UI puis l'insérer en ressource.
     let mut arena_grid = ArenaGrid::new(window_width, window_height);
     arena_grid.init_obstacles();
 
     // Charger le background avant de le spawn
     let bg_handle = asset_server.load("ui/arena_bg.png");
 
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
             Transform::from_xyz(x, center_y, 1.0),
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
             Transform::from_xyz(center_x, y, 1.0),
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
             /* ---------- Background ---------- */
             parent.spawn((
                 Node {
                     width: Val::Percent(100.0),
                     height: Val::Percent(100.0),
                     ..default()
                 },
                 ImageNode::new(bg_handle),
             ));
 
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
                                asset_server,
                            );
                            spawn_popup_button(
                                buttons,
                                "Non",
                                CancelQuitButton,
                                asset_server,
                            );
                        });
                });
        });
}

fn spawn_popup_button<C: Component>(
    parent: &mut ChildBuilder,
    label: &str,
    component: C,
    _asset_server: &Res<AssetServer>,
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

/* ===================== Cleanup ===================== */

fn cleanup_arena(mut commands: Commands, query: Query<Entity, With<ArenaScreen>>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}