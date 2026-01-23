use crate::client::{network, session};
use bevy::prelude::*;
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::sync::OnceLock;

use super::{AppState, LoggedUser};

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
            .add_event::<SessionCheckResult>()
            .add_systems(
                OnEnter(AppState::Loading),
                (setup_loading_ui, check_session),
            )
            .add_systems(
                Update,
                (poll_session_results, handle_session_result).run_if(in_state(AppState::Loading)),
            )
            .add_systems(OnExit(AppState::Loading), cleanup_loading_ui);
    }
}

#[derive(Component)]
struct LoadingScreen;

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

    // Écran de loading simple
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
            LoadingScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Loading..."),
                TextFont {
                    font_size: 40.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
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
    mut ev_session: EventWriter<SessionCheckResult>,
) {
    while let Ok(result) = session_channel.receiver.try_recv() {
        ev_session.send(result);
    }
}

fn handle_session_result(
    mut events: EventReader<SessionCheckResult>,
    mut next_state: ResMut<NextState<AppState>>,
    mut logged_user: ResMut<LoggedUser>,
) {
    for event in events.read() {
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
