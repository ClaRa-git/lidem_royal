use crate::client::{asset_cache::UiAssetCache, game_data::GameData, network, session};
use bevy::prelude::*;
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::sync::OnceLock;
use std::time::Duration;

use super::{AppState, LoggedUser};

// Loading screen colors - matching Clash Royale theme
const LOADING_BG: Color = Color::srgb(0.1, 0.1, 0.1);
const PROGRESS_BAR_BG: Color = Color::srgb(0.2, 0.2, 0.25);
const PROGRESS_BAR_FILL: Color = Color::srgb(0.3, 0.6, 0.9); // Blue
const PROGRESS_BORDER: Color = Color::srgb(0.95, 0.82, 0.45); // Gold
const TEXT_COLOR: Color = Color::WHITE;

/// Runtime Tokio global partagé
static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
const MIN_LOADING_DELAY_MS: u64 = 2000;

fn get_runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("http-worker")
            .enable_all()
            .build()
            .unwrap()
    })
}

async fn send_result_with_delay(sender: Sender<SessionCheckResult>, result: SessionCheckResult) {
    tokio::time::sleep(Duration::from_millis(MIN_LOADING_DELAY_MS)).await;
    let _ = sender.send(result);
}

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SessionCheckChannel>()
            .init_resource::<GameDataChannel>()
            .init_resource::<LoadingProgress>()
            .init_resource::<LoadingStatusTimer>()
            .add_event::<SessionCheckResult>()
            .add_systems(
                OnEnter(AppState::Loading),
                (
                    setup_loading_ui,
                    reset_loading_progress,
                    reset_loading_status_timer,
                    check_session,
                    load_game_data,
                ),
            )
            .add_systems(
                Update,
                (
                    update_loading_progress,
                    update_loading_ui,
                    update_loading_status,
                    poll_session_results,
                    poll_game_data_results,
                    handle_session_result,
                )
                    .run_if(in_state(AppState::Loading)),
            )
            .add_systems(OnExit(AppState::Loading), cleanup_loading_ui);
    }
}

#[derive(Component)]
struct LoadingScreen;

#[derive(Component)]
struct LoadingBarFill;

#[derive(Component)]
struct LoadingPercentText;

#[derive(Component)]
struct LoadingStatusText;

#[derive(Event)]
struct SessionCheckResult {
    has_session: bool,
    username: Option<String>,
    icon_url: Option<String>,
}

#[derive(Resource)]
struct SessionCheckChannel {
    sender: Sender<SessionCheckResult>,
    receiver: Receiver<SessionCheckResult>,
}

#[derive(Resource)]
struct GameDataChannel {
    sender: Sender<GameDataResult>,
    receiver: Receiver<GameDataResult>,
}

struct GameDataResult {
    success: bool,
    game_data: Option<GameData>,
}

#[derive(Resource)]
struct LoadingProgress {
    elapsed: f32,
    duration: f32,
    total_assets: usize,
    loaded_assets: usize,
    network_done: bool,
    assets_loaded: bool,
    session_result: Option<SessionCheckResult>,
    session_checked: bool,
    session_wait_secs: f32,
    game_data_loaded: bool,
}

#[derive(Resource)]
struct LoadingStatusTimer(Timer);

impl Default for LoadingStatusTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(3.0, TimerMode::Once))
    }
}

impl Default for LoadingProgress {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            duration: (MIN_LOADING_DELAY_MS as f32) / 1000.0,
            total_assets: 0,
            loaded_assets: 0,
            network_done: false,
            assets_loaded: false,
            session_result: None,
            session_checked: false,
            session_wait_secs: 0.0,
            game_data_loaded: false,
        }
    }
}

impl Default for SessionCheckChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

impl Default for GameDataChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

fn setup_loading_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Insert the UiAssetCache resource to start loading assets
    commands.insert_resource(UiAssetCache::load(&asset_server));
    
    let font = asset_server.load("fonts/Bungee-Regular.ttf");

    commands.spawn((Camera2d, LoadingScreen));

    //  Grand Conteneur de fond (Remplissage Desktop sur les côtés)
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ImageNode::new(asset_server.load("images/backgrounds/background.png")), 
            LoadingScreen,
        ))
        .with_children(|root| {
            // 2. Cadre du Jeu (Touche le haut et le bas, ratio préservé)
            root.spawn((
                Node {
                    height: Val::Percent(100.0), // Touche le haut et le bas
                    aspect_ratio: Some(480.0 / 900.0), // Garde la proportion mobile
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ImageNode::new(asset_server.load("ui/login_bg.png")),
            ))
            .with_children(|parent| {
                // Statut de connexion
                parent.spawn((
                    Text::new("Connexion au serveur..."),
                    TextFont { 
                        font: font.clone(),
                        font_size: 26.0, 
                        ..default() 
                    },
                    TextColor(Color::srgb(1.0, 0.95, 0.75)),
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(80.0), // Un peu plus haut pour l'esthétique
                        ..default()
                    },
                    LoadingStatusText,
                ));

                // Barre de progression
                parent.spawn((
                    Node {
                        width: Val::Percent(80.0),
                        height: Val::Px(26.0),
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(40.0),
                        border: UiRect::all(Val::Px(2.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.10, 0.10, 0.16)),
                    BorderColor(Color::srgb(0.35, 0.45, 0.65)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.25, 0.65, 1.0)),
                        LoadingBarFill,
                    ));
                    bar.spawn((
                        Text::new("0%"),
                        TextFont { 
                            font: font.clone(),
                            font_size: 14.0, 
                            ..default() 
                        },
                        TextColor(Color::WHITE),
                        LoadingPercentText,
                    ));
                });
            });
        });
}

fn reset_loading_progress(mut progress: ResMut<LoadingProgress>) {
    *progress = LoadingProgress::default();
}

fn reset_loading_status_timer(mut timer: ResMut<LoadingStatusTimer>) {
    timer.0.reset();
}

fn update_loading_progress(
    time: Res<Time>,
    mut progress: ResMut<LoadingProgress>,
    asset_cache: Option<Res<UiAssetCache>>,
    asset_server: Res<AssetServer>,
) {
    if progress.duration <= 0.0 {
        progress.elapsed = 0.0;
        return;
    }
    progress.elapsed = (progress.elapsed + time.delta_secs()).min(progress.duration);

    // Track asset loading progress
    if let Some(cache) = asset_cache {
        // Count total assets (8 assets in UiAssetCache)
        progress.total_assets = 8;

        let mut loaded = 0;
        if asset_server.is_loaded_with_dependencies(cache.font.id()) { loaded += 1; }
        if asset_server.is_loaded_with_dependencies(cache.login_bg.id()) { loaded += 1; }
        if asset_server.is_loaded_with_dependencies(cache.logo.id()) { loaded += 1; }
        if asset_server.is_loaded_with_dependencies(cache.user_icon.id()) { loaded += 1; }
        if asset_server.is_loaded_with_dependencies(cache.pwd_icon.id()) { loaded += 1; }
        if asset_server.is_loaded_with_dependencies(cache.register_button.id()) { loaded += 1; }
        if asset_server.is_loaded_with_dependencies(cache.login_button.id()) { loaded += 1; }
        if asset_server.is_loaded_with_dependencies(cache.soldat_folder.id()) { loaded += 1; }

        progress.loaded_assets = loaded;

        if loaded == progress.total_assets {
            progress.assets_loaded = true;
        }
    }

    // Track session check timeout
    if !progress.network_done {
        progress.session_wait_secs += time.delta_secs();
        progress.session_checked = true;
    }
}

fn compute_progress(progress: &LoadingProgress) -> f32 {
    let time_ratio = if progress.duration <= 0.0 {
        1.0
    } else {
        (progress.elapsed / progress.duration).clamp(0.0, 1.0)
    };

    let asset_ratio = if progress.total_assets == 0 {
        0.0
    } else {
        (progress.loaded_assets as f32 / progress.total_assets as f32).clamp(0.0, 1.0)
    };

    let network_ratio = if progress.network_done { 1.0 } else { 0.0 };
    
    let game_data_ratio = if progress.game_data_loaded { 1.0 } else { 0.0 };

    ((time_ratio * 0.2) + (asset_ratio * 0.4) + (network_ratio * 0.2) + (game_data_ratio * 0.2)).clamp(0.0, 1.0)
}

fn update_loading_ui(
    progress: Res<LoadingProgress>,
    mut bar_query: Query<&mut Node, With<LoadingBarFill>>,
    mut text_query: Query<&mut Text, With<LoadingPercentText>>,
) {
    if !progress.is_changed() {
        return;
    }

    let ratio = compute_progress(&progress);
    let percent_text = format!("{}%", (ratio * 100.0).round() as u32);

    for mut node in &mut bar_query {
        node.width = Val::Percent(ratio * 100.0);
    }

    for mut text in &mut text_query {
        **text = percent_text.clone();
    }
}

fn update_loading_status(
    time: Res<Time>,
    mut timer: ResMut<LoadingStatusTimer>,
    mut status_query: Query<&mut Visibility, With<LoadingStatusText>>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        for mut visibility in &mut status_query {
            *visibility = Visibility::Hidden;
        }
    }
}

fn check_session(session_channel: Res<SessionCheckChannel>) {
    let sender = session_channel.sender.clone();

    // Charger le token depuis le fichier
    if let Some(token) = session::load_token() {
        println!("[LOADING] Token trouvé, vérification...");

        let rt = get_runtime();
        rt.spawn(async move {
            match network::verify_session(token).await {
                Ok(response) if response.success => {
                    println!("[LOADING] Session valide: {:?}", response.username);
                    println!("[LOADING] icon_url reçu: {:?}", response.icon_url);
                    send_result_with_delay(
                        sender,
                        SessionCheckResult {
                            has_session: true,
                            username: response.username,
                            icon_url: response.icon_url,
                        },
                    )
                    .await;
                }
                _ => {
                    println!("[LOADING] Session invalide");
                    send_result_with_delay(
                        sender,
                        SessionCheckResult {
                            has_session: false,
                            username: None,
                            icon_url: None,
                        },
                    )
                    .await;
                }
            }
        });
    } else {
        println!("[LOADING] Aucun token trouvé");
        // Pas de token, on envoie le résultat avec un délai minimal
        let rt = get_runtime();
        rt.spawn(async move {
            send_result_with_delay(
                sender,
                SessionCheckResult {
                    has_session: false,
                    username: None,
                    icon_url: None,
                },
            )
            .await;
        });
    }
}


fn poll_session_results(
    session_channel: Res<SessionCheckChannel>,
    mut progress: ResMut<LoadingProgress>,
) {
    while let Ok(result) = session_channel.receiver.try_recv() {
        progress.session_result = Some(result);
        progress.network_done = true;
    }
}

fn load_game_data(game_data_channel: Res<GameDataChannel>) {
    let sender = game_data_channel.sender.clone();

    println!("[LOADING] Chargement des données du jeu...");

    let rt = get_runtime();
    rt.spawn(async move {
        let mut game_data = GameData::new();
        match game_data.cache_mut().load().await {
            Ok(()) => {
                println!("[LOADING] Données du jeu chargées ({} cartes)", game_data.cache().get_all_cards().len());
                let _ = sender.send(GameDataResult {
                    success: true,
                    game_data: Some(game_data),
                });
            }
            Err(e) => {
                println!("[LOADING] Erreur chargement données: {}", e);
                let _ = sender.send(GameDataResult {
                    success: false,
                    game_data: None,
                });
            }
        }
    });
}

fn poll_game_data_results(
    mut commands: Commands,
    game_data_channel: Res<GameDataChannel>,
    mut progress: ResMut<LoadingProgress>,
    existing_game_data: Option<Res<GameData>>,
) {
    // If GameData already exists, mark as loaded and drain the channel
    if existing_game_data.is_some() {
        progress.game_data_loaded = true;
        // Drain any pending results to avoid stale data
        while game_data_channel.receiver.try_recv().is_ok() {}
        return;
    }
    
    while let Ok(result) = game_data_channel.receiver.try_recv() {
        progress.game_data_loaded = result.success;
        
        if let Some(game_data) = result.game_data {
            commands.insert_resource(game_data);
            println!("[LOADING] GameData insérée comme ressource");
        }
    }
}

fn handle_session_result(
    mut next_state: ResMut<NextState<AppState>>,
    mut logged_user: ResMut<LoggedUser>,
    mut progress: ResMut<LoadingProgress>,
) {
    // Only transition when progress bar has reached at least 95%
    // This ensures smooth visual feedback before transitioning
    let current = compute_progress(&progress);
    if current < 0.95 {
        return;
    }

    // Ensure assets are loaded
    if !progress.assets_loaded {
        return;
    }
    
    // Ensure game data is loaded
    if !progress.game_data_loaded {
        return;
    }

    if progress.session_result.is_none() && progress.session_checked && progress.session_wait_secs > 3.0 {
        println!("[LOADING] Session check timeout, redirection vers Login");
        progress.session_result = Some(SessionCheckResult {
            has_session: false,
            username: None,
            icon_url: None,
        });
    }

    if let Some(event) = progress.session_result.take() {
        if event.has_session {
            if let Some(username) = event.username {
                println!("[LOADING] Auto-login réussi: {}", username);
                logged_user.username = username;
                if let Some(icon_url) = event.icon_url {
                    println!("[LOADING] Avatar path appliqué: {}", icon_url);
                    logged_user.avatar_path = icon_url;
                } else {
                    println!("[LOADING] Aucun icon_url reçu");
                }
                next_state.set(AppState::Home);
            } else {
                next_state.set(AppState::Login);
            }
        } else {
            println!("[LOADING] Pas de session, redirection vers Login");
            next_state.set(AppState::Login);
        }
    }
}

fn cleanup_loading_ui(mut commands: Commands, query: Query<Entity, With<LoadingScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
