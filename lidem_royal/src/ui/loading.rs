use crate::client::{asset_cache::UiAssetCache, network, session};
use bevy::prelude::*;
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::sync::OnceLock;

use super::{AppState, LoggedUser};

// Loading screen colors - matching Clash Royale theme
const LOADING_BG: Color = Color::srgb(0.1, 0.1, 0.1);
const PROGRESS_BAR_BG: Color = Color::srgb(0.2, 0.2, 0.25);
const PROGRESS_BAR_FILL: Color = Color::srgb(0.3, 0.6, 0.9); // Blue
const PROGRESS_BORDER: Color = Color::srgb(0.95, 0.82, 0.45); // Gold
const TEXT_COLOR: Color = Color::WHITE;

/// Runtime Tokio global partagé
static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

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

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SessionCheckChannel>()
            .init_resource::<LoadingProgress>()
            .add_event::<SessionCheckResult>()
            .add_systems(OnEnter(AppState::Loading), (setup_asset_cache, setup_loading_ui))
            .add_systems(
                Update,
                (update_loading_progress, poll_session_results, handle_session_result)
                    .run_if(in_state(AppState::Loading)),
            )
            .add_systems(OnExit(AppState::Loading), cleanup_loading_ui);
    }
}

#[derive(Component)]
struct LoadingScreen;

#[derive(Component)]
struct ProgressBarFill;

#[derive(Component)]
struct ProgressText;

#[derive(Component)]
struct StatusText;

#[derive(Resource)]
struct LoadingProgress {
    current: f32,  // 0.0 to 1.0
    assets_loaded: bool,
    session_checked: bool,
    session_wait_secs: f32,
    session_result: Option<SessionCheckResult>,
}

impl Default for LoadingProgress {
    fn default() -> Self {
        Self {
            current: 0.0,
            assets_loaded: false,
            session_checked: false,
            session_wait_secs: 0.0,
            session_result: None,
        }
    }
}

fn setup_asset_cache(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    asset_cache: Option<Res<UiAssetCache>>,
) {
    if asset_cache.is_none() {
        commands.insert_resource(UiAssetCache::load(&asset_server));
    }
}

#[derive(Event)]
struct SessionCheckResult {
    has_session: bool,
    username: Option<String>,
}

#[derive(Resource)]
struct SessionCheckChannel {
    sender: Sender<SessionCheckResult>,
    receiver: Receiver<SessionCheckResult>,
}

impl Default for SessionCheckChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

fn setup_loading_ui(mut commands: Commands) {
    // Caméra pour l'UI
    commands.spawn((Camera2d, LoadingScreen));

    // Full screen container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(LOADING_BG),
            LoadingScreen,
        ))
        .with_children(|parent| {
            // Centered column layout
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(20.0),
                    ..default()
                })
                .with_children(|col| {
                    // Title text
                    col.spawn((
                        Text::new("LIDEM ROYALE"),
                        TextFont {
                            font_size: 48.0,
                            ..default()
                        },
                        TextColor(PROGRESS_BORDER), // Gold color for title
                    ));

                    // Percentage text
                    col.spawn((
                        Text::new("0%"),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(TEXT_COLOR),
                        ProgressText,
                    ));

                    // Progress bar container (gold border)
                    col.spawn((
                        Node {
                            width: Val::Px(336.0), // 70% of 480px window width
                            height: Val::Px(30.0),
                            padding: UiRect::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(PROGRESS_BORDER),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|bar_outer| {
                        // Inner dark background
                        bar_outer
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(PROGRESS_BAR_BG),
                                BorderRadius::all(Val::Px(5.0)),
                            ))
                            .with_children(|bar_inner| {
                                // Blue fill (starts at 0% width, grows to 100%)
                                bar_inner.spawn((
                                    Node {
                                        width: Val::Percent(0.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(PROGRESS_BAR_FILL),
                                    ProgressBarFill,
                                ));
                            });
                    });

                    // Status text
                    col.spawn((
                        Text::new("Initializing..."),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(TEXT_COLOR),
                        StatusText,
                    ));
                });
        });
}

fn update_loading_progress(
    time: Res<Time>,
    mut progress: ResMut<LoadingProgress>,
    mut query_fill: Query<&mut Node, (With<ProgressBarFill>, Without<ProgressText>, Without<StatusText>)>,
    mut query_text: Query<&mut Text, (With<ProgressText>, Without<StatusText>)>,
    mut query_status: Query<&mut Text, With<StatusText>>,
    session_channel: Res<SessionCheckChannel>,
    asset_cache: Res<UiAssetCache>,
    asset_server: Res<AssetServer>,
) {
    // Increment progress (speed: 0.45 per second = ~2.2 seconds total)
    progress.current += time.delta_secs() * 0.45;
    progress.current = progress.current.min(1.0);

    let percentage = (progress.current * 100.0) as i32;

    // Update progress bar fill width
    if let Ok(mut node) = query_fill.get_single_mut() {
        node.width = Val::Percent(progress.current * 100.0);
    }

    // Update percentage text
    if let Ok(mut text) = query_text.get_single_mut() {
        text.0 = format!("{}%", percentage);
    }

    // Update status text and trigger actions based on progress
    if let Ok(mut status) = query_status.get_single_mut() {
        // Stage 1: 0-30% - Initializing
        if progress.current < 0.30 {
            status.0 = "Initializing...".to_string();
        }
        // Stage 2: 30-85% - Loading UI assets (real operation)
        else if progress.current < 0.85 {
            if !progress.assets_loaded {
                status.0 = "Loading assets...".to_string();
                if asset_cache.is_loaded(&asset_server) {
                    progress.assets_loaded = true;
                } else if progress.current > 0.84 {
                    progress.current = 0.84;
                }
            } else {
                status.0 = "Finalizing...".to_string();
            }
        }
        // Stage 3: 85-100% - Verifying session (real operation)
        else {
            if !progress.session_checked {
                status.0 = "Verifying session...".to_string();
                progress.session_checked = true;
                progress.session_wait_secs = 0.0;

                // Trigger actual session check
                check_session_internal(session_channel);
            } else if progress.session_result.is_none() {
                progress.session_wait_secs += time.delta_secs();
            } else if progress.current >= 0.99 {
                status.0 = "Ready!".to_string();
            }
        }
    }
}

fn check_session_internal(session_channel: Res<SessionCheckChannel>) {
    let sender = session_channel.sender.clone();

    // Charger le token depuis le fichier
    if let Some(token) = session::load_token() {
        println!("[LOADING] Token trouvé, vérification...");

        let rt = get_runtime();
        rt.spawn(async move {
            match network::verify_session(token).await {
                Ok(response) if response.success => {
                    println!("[LOADING] Session valide: {:?}", response.username);
                    sender
                        .send(SessionCheckResult {
                            has_session: true,
                            username: response.username,
                        })
                        .ok();
                }
                _ => {
                    println!("[LOADING] Session invalide");
                    sender
                        .send(SessionCheckResult {
                            has_session: false,
                            username: None,
                        })
                        .ok();
                }
            }
        });
    } else {
        println!("[LOADING] Aucun token trouvé");
        // Pas de token, on envoie directement le résultat
        sender
            .send(SessionCheckResult {
                has_session: false,
                username: None,
            })
            .ok();
    }
}


fn poll_session_results(
    session_channel: Res<SessionCheckChannel>,
    mut progress: ResMut<LoadingProgress>,
) {
    while let Ok(result) = session_channel.receiver.try_recv() {
        progress.session_result = Some(result);
    }
}

fn handle_session_result(
    mut next_state: ResMut<NextState<AppState>>,
    mut logged_user: ResMut<LoggedUser>,
    mut progress: ResMut<LoadingProgress>,
    asset_cache: Res<UiAssetCache>,
    asset_server: Res<AssetServer>,
) {
    // Only transition when progress bar has reached at least 95%
    // This ensures smooth visual feedback before transitioning
    if progress.current < 0.95 {
        return;
    }

    if !progress.assets_loaded && !asset_cache.is_loaded(&asset_server) {
        return;
    }

    if progress.session_result.is_none() && progress.session_checked && progress.session_wait_secs > 3.0 {
        println!("[LOADING] Session check timeout, redirection vers Login");
        progress.session_result = Some(SessionCheckResult {
            has_session: false,
            username: None,
        });
    }

    if let Some(event) = progress.session_result.take() {
        if event.has_session {
            if let Some(username) = &event.username {
                logged_user.username = username.clone();
                println!("[LOADING] Auto-login réussi: {}", username);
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
