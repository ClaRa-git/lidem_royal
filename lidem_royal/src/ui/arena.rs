use super::AppState;
use bevy::prelude::*;
use bevy::tasks::AsyncComputeTaskPool;
use crate::ui::timer::CombatManager;

/* ===================== Components ===================== */

use crate::components::{
    deck_battle::{setup_deck_ui, setup_elixir_bar},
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
}

#[derive(Component)]
struct TroopMovement {
    direction: Vec2,
}

#[derive(Component)]
struct TroopAnimation {
    timer: Timer,
    current_frame: usize,
    frames: Vec<Handle<Image>>,
}

// Health bar components (children of a Troop entity)
#[derive(Component)]
struct HealthBarBg;

#[derive(Component)]
struct HealthBarFg;

// Timer used to fade-out and despawn dead troops
#[derive(Component)]
struct DeathTimer(Timer);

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

// Event for card play
#[derive(Event)]
struct PlayCardEvent {
    card_id: usize,
    position: Vec2,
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
            .add_event::<PlayCardEvent>()
            .add_systems(OnEnter(AppState::Arena), (
                setup_camera,
                setup_arena,
                setup_deck_ui,
                setup_elixir_bar,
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
                    troop_movement_system,
                    update_health_bars_system,
                    troop_animation_system,
                    handle_deaths_system,
                    process_death_timer_system,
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
                    // Snap to grid center
                    let snapped_pos = grid.grid_to_screen(col, row);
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

/* ===================== Troop Systems ===================== */

fn spawn_troop_system(
    mut commands: Commands,
    mut event_reader: EventReader<PlayCardEvent>,
    asset_server: Res<AssetServer>,
    mut elixir_query: Query<&mut crate::components::elixir::ElixirBar>,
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

        let troop_id = card_data.troop_id.as_str();

        let total_frames = match troop_id {
            "soldier" => 32,
            "dog" => 18,
            _ => 18,
        };

        // Preload all animation frames
        let mut frames = Vec::new();
        for frame_num in 1..=total_frames {
            let frame_path = format!("troops/{}/walk_front/{:02}.png", troop_id, frame_num);
            frames.push(asset_server.load(frame_path));
        }

        let first_frame = frames[0].clone();

        commands.spawn((
            Sprite {
                image: first_frame,
                custom_size: Some(Vec2::new(40.0, 40.0)),
                ..default()
            },
            Transform::from_xyz(event.position.x, event.position.y, 10.0),
            Troop {
                id: event.card_id,
                health: 100.0,
                max_health: 100.0,
            },
            TroopMovement {
                direction: Vec2::new(0.0, -1.0), // Downward toward enemy
            },
            TroopAnimation {
                timer: Timer::from_seconds(0.08, TimerMode::Repeating),
                current_frame: 0,
                frames,
            },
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

            // Foreground bar (scaled with health) - blue
            parent.spawn((
                Sprite {
                    color: Color::srgba(0.2, 0.6, 1.0, 1.0),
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
    mut troop_query: Query<(&TroopMovement, &mut Transform), With<Troop>>,
    paused: Res<GamePaused>,
    grid: Res<ArenaGrid>,
) {
    if paused.0 {
        return;
    }

    let speed = 50.0; // pixels per second

    for (movement, mut transform) in troop_query.iter_mut() {
        // Calculate new position
        let new_x = transform.translation.x + movement.direction.x * speed * time.delta_secs();
        let new_y = transform.translation.y + movement.direction.y * speed * time.delta_secs();
        let new_pos = Vec2::new(new_x, new_y);

        // Only move if the new position is inside the grid
        if grid.screen_to_grid(new_pos).is_some() {
            transform.translation.x = new_x;
            transform.translation.y = new_y;
        }
    }
}

fn troop_animation_system(
    time: Res<Time>,
    mut troop_query: Query<(&mut TroopAnimation, &mut Sprite)>,
    paused: Res<GamePaused>,
) {
    if paused.0 {
        return;
    }

    for (mut animation, mut sprite) in troop_query.iter_mut() {
        animation.timer.tick(time.delta());

        if animation.timer.just_finished() {
            animation.current_frame = (animation.current_frame + 1) % animation.frames.len();
            sprite.image = animation.frames[animation.current_frame].clone();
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