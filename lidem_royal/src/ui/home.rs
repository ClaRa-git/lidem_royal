use super::{AppState, LoggedUser};
use super::settings::AudioSettings;
use super::shop::CooksResource;
use crate::client::{network, session};
use crate::ui::components::navbar::spawn_navbar;
use bevy::audio::{AudioSink, Volume};
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::sync::OnceLock;

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HomeAvatarResource>()
            .init_resource::<HomeAvatarLoadChannel>()
            .add_event::<HomeAvatarLoadResult>()
            .add_systems(OnEnter(AppState::Home), setup_home_ui)
            .add_systems(
                Update,
                (
                    handle_settings_button,
                    handle_play_button,
                    update_home_music_volume,
                    poll_home_avatar_load,
                    handle_home_avatar_load_result,
                    update_home_avatar_display,
                )
                    .run_if(in_state(AppState::Home)),
            )
            .add_systems(OnExit(AppState::Home), cleanup_home_ui);
    }
}

/// Ressource stockant l'avatar chargé dynamiquement pour la page Home.
#[derive(Resource, Default)]
struct HomeAvatarResource {
    handle: Option<Handle<Image>>,
}

#[derive(Resource)]
struct HomeAvatarLoadChannel {
    sender: Sender<HomeAvatarLoadResult>,
    receiver: Receiver<HomeAvatarLoadResult>,
}

impl Default for HomeAvatarLoadChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Event, Clone)]
struct HomeAvatarLoadResult {
    bytes: Option<Vec<u8>>,
    icon_url: Option<String>,
}

static TOKIO_RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn get_runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
    })
}

fn is_remote_avatar_path(path: &str) -> bool {
    path.starts_with("http") || path.starts_with("/download_avatar")
}

fn request_home_avatar(channel: &HomeAvatarLoadChannel, path: String) {
    let sender = channel.sender.clone();
    get_runtime().spawn(async move {
        let full_url = if path.starts_with("http") {
            path.clone()
        } else {
            format!("{}{}", network::server_url(), path)
        };
        let icon_url = Some(path);
        let result = match network::fetch_image_bytes(full_url).await {
            Ok(bytes) => HomeAvatarLoadResult {
                bytes: Some(bytes),
                icon_url: icon_url.clone(),
            },
            Err(_) => HomeAvatarLoadResult {
                bytes: None,
                icon_url,
            },
        };
        sender.send(result).ok();
    });
}

fn request_home_avatar_from_session(channel: &HomeAvatarLoadChannel, token: String) {
    let sender = channel.sender.clone();
    get_runtime().spawn(async move {
        let response = match network::verify_session(token).await {
            Ok(r) if r.success => r,
            _ => {
                sender
                    .send(HomeAvatarLoadResult {
                        bytes: None,
                        icon_url: None,
                    })
                    .ok();
                return;
            }
        };
        let Some(path) = response.icon_url else {
            sender
                .send(HomeAvatarLoadResult {
                    bytes: None,
                    icon_url: None,
                })
                .ok();
            return;
        };
        let full_url = if path.starts_with("http") {
            path.clone()
        } else {
            format!("{}{}", network::server_url(), path)
        };
        let result = match network::fetch_image_bytes(full_url).await {
            Ok(bytes) => HomeAvatarLoadResult {
                bytes: Some(bytes),
                icon_url: Some(path),
            },
            Err(_) => HomeAvatarLoadResult {
                bytes: None,
                icon_url: Some(path),
            },
        };
        sender.send(result).ok();
    });
}

fn create_placeholder_avatar(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let rgba = [120u8, 130, 150, 255];
    let image = Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    images.add(image)
}

fn load_avatar_from_bytes(bytes: &[u8], images: &mut Assets<Image>) -> Result<Handle<Image>, String> {
    let dynamic = image::load_from_memory(bytes).map_err(|_| "Format invalide".to_string())?;
    let img = Image::from_dynamic(dynamic, true, RenderAssetUsages::RENDER_WORLD);
    Ok(images.add(img))
}

fn load_avatar_from_path(path: &str, images: &mut Assets<Image>) -> Result<Handle<Image>, String> {
    if path.trim().is_empty() {
        return Err("Chemin vide".to_string());
    }
    let bytes = std::fs::read(path).map_err(|_| "Impossible de lire le fichier".to_string())?;
    load_avatar_from_bytes(&bytes, images)
}

#[derive(Component)]
struct HomeScreen;


#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct SettingsButton;

/// Marqueur pour la musique d'intro (en boucle sur la page Home).
#[derive(Component)]
struct HomeMusic;

#[derive(Component)]
struct HomeAvatarPreview;

fn setup_home_ui(
    mut commands: Commands,
    logged_user: Res<LoggedUser>,
    cooks: Res<CooksResource>,
    audio_settings: Res<AudioSettings>,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    home_avatar_channel: Res<HomeAvatarLoadChannel>,
    mut home_avatar: ResMut<HomeAvatarResource>,
) {
    home_avatar.handle = None;

    let avatar_path = logged_user.avatar_path.trim().to_string();
    let initial_handle = if is_remote_avatar_path(&avatar_path) {
        home_avatar.handle = None;
        request_home_avatar(&home_avatar_channel, avatar_path);
        Some(create_placeholder_avatar(&mut images))
    } else if avatar_path.is_empty() {
        if let Some(token) = session::load_token() {
            home_avatar.handle = None;
            request_home_avatar_from_session(&home_avatar_channel, token);
            Some(create_placeholder_avatar(&mut images))
        } else {
            Some(asset_server.load("cards/soldat.png"))
        }
    } else {
        load_avatar_from_path(&avatar_path, &mut images)
            .ok()
            .or_else(|| Some(asset_server.load("cards/soldat.png")))
    };
    let font: Handle<Font> = asset_server.load("fonts/Bungee-Regular.ttf");

    commands.spawn((Camera2d, HomeScreen));



    // 🎵 Musique d'intro
    let music_handle = asset_server.load("sounds/music_intro.mp3");
    commands.spawn((
        AudioPlayer::new(music_handle),
        PlaybackSettings {
            volume: Volume::new(audio_settings.music_volume),
            ..PlaybackSettings::LOOP
        },
        HomeMusic,
        HomeScreen,
    ));

    // 🌄 BACKGROUND FULLSCREEN
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
            HomeScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                ImageNode::new(asset_server.load("images/backgrounds/background.png")),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Auto,
                    min_height: Val::Percent(100.0),
                    ..default()
                },
            ));
        });

    // 🌑 Voile sombre pour lisibilité
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
        HomeScreen,
    ));

    // 🧱 ROOT UI
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::NONE),
            HomeScreen,
        ))
        .with_children(|parent| {

            // ───── HEADER PROFIL (header_background + profil.png réduit + avatar + pseudo + cooks + trophies) ─────
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(100.0),
                        flex_shrink: 0.0,
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::FlexStart,
                        align_items: AlignItems::Center,
                        padding: UiRect::left(Val::Px(16.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ))
                .with_children(|header| {
                    // 1. Background header_background.png (plein écran du header)
                    header.spawn((
                        ImageNode::new(asset_server.load("ui/header/header_background.png")),
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        ZIndex(-2),
                    ));

                    // 2. Conteneur profil centré (profil.png réduit à ~75% + contenu)
                    header
                        .spawn((
                            Node {
                                width: Val::Percent(75.0),
                                max_width: Val::Px(380.0),
                                height: Val::Px(72.0),
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                padding: UiRect::horizontal(Val::Px(12.0)),
                                ..default()
                            },
                        ))
                        .with_children(|profil_bar| {
                            // profil.png réduit en arrière-plan
                            profil_bar.spawn((
                                ImageNode::new(asset_server.load("ui/header/profil.png")),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                ZIndex(-1),
                            ));

                            // Avatar (cercle gauche) - icône utilisateur chargée dynamiquement
                            let handle = initial_handle.unwrap_or_else(|| asset_server.load("cards/soldat.png"));
                            profil_bar.spawn((
                                ImageNode::new(handle),
                                Node {
                                    width: Val::Px(48.0),
                                    height: Val::Px(48.0),
                                    overflow: Overflow::clip(),
                                    margin: UiRect::right(Val::Px(10.0)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BorderRadius::all(Val::Percent(50.0)),
                                HomeAvatarPreview,
                            ));

                            // Colonne: pseudo + (cooks | trophies)
                            profil_bar.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                flex_grow: 1.0,
                                row_gap: Val::Px(4.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::FlexStart,
                                ..default()
                            }).with_children(|col| {
                                // Pseudo
                                col.spawn((
                                    Text::new(logged_user.username.clone()),
                                    TextFont { font: font.clone(), font_size: 16.0, ..default() },
                                    TextColor(Color::srgb(0.2, 0.25, 0.35)),
                                ));

                                // Ligne cooks + trophies
                                col.spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(12.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                }).with_children(|row| {
                                    // Cooks
                                    row.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(4.0),
                                        ..default()
                                    }).with_children(|cooks_node| {
                                        cooks_node.spawn((
                                            ImageNode::new(asset_server.load("images/icons/cooks.png")),
                                            Node { width: Val::Px(18.0), height: Val::Px(18.0), ..default() },
                                        ));
                                        cooks_node.spawn((
                                            Text::new(format!("{}", cooks.owned)),
                                            TextFont { font: font.clone(), font_size: 14.0, ..default() },
                                            TextColor(Color::srgb(0.2, 0.25, 0.35)),
                                        ));
                                    });

                                    // Trophies (placeholder 0 - API à venir)
                                    row.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(4.0),
                                        ..default()
                                    }).with_children(|trophies_node| {
                                        trophies_node.spawn((
                                            ImageNode::new(asset_server.load("images/icons/trophie.png")),
                                            Node { width: Val::Px(18.0), height: Val::Px(18.0), ..default() },
                                        ));
                                        trophies_node.spawn((
                                            Text::new("0"),
                                            TextFont { font: font.clone(), font_size: 14.0, ..default() },
                                            TextColor(Color::srgb(0.2, 0.25, 0.35)),
                                        ));
                                    });
                                });
                            });
                        });
                });

            // ───── CENTRE ─────
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: Val::Percent(2.0),
                        padding: UiRect::bottom(Val::Percent(12.0)),
                        ..default()
                    },
                ))
                .with_children(|content| {

                    // Image centrale
                    content.spawn((
                        ImageNode::new(asset_server.load("images/icons/map1_rogned.png")),
                        Node {
                            height: Val::Percent(60.0),
                            aspect_ratio: Some(408.0 / 612.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));

                    // 🎮 BOUTON AVEC IMAGE
                    content
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(200.0),      // largeur fixe
                                height: Val::Px(70.0),      // ⬅️ hauteur plus grande
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },

                            ImageNode::new(asset_server.load("images/icons/piece_violette.png")),
                            PlayButton,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Text::new("Lancer une partie"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 14.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                Node {
                                    margin: UiRect::top(Val::Px(12.0)), // ⬅️ décale vers le bas
                                    ..default()
                                },
                            ));
                        });
                });

            // ───── NAVBAR ─────
            spawn_navbar(parent, &asset_server);
        });
}

fn update_home_music_volume(
    audio_settings: Res<AudioSettings>,
    music_query: Query<&AudioSink, With<HomeMusic>>,
) {
    if !audio_settings.is_changed() {
        return;
    }

    for sink in &music_query {
        sink.set_volume(audio_settings.music_volume);
    }
}



fn handle_settings_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<SettingsButton>)>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.5, 0.5, 0.5));
                next_state.set(AppState::Settings);
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.3, 0.7, 1.0));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.2, 0.6, 0.9));
            }
        }
    }
}

fn handle_play_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<PlayButton>)>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.5, 0.5, 0.5));
                next_state.set(AppState::Arena);
            }
            Interaction::Hovered => *color = BackgroundColor(Color::srgb(0.3, 0.7, 1.0)),
            Interaction::None => *color = BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
        }
    }
}

fn poll_home_avatar_load(
    home_avatar_channel: Res<HomeAvatarLoadChannel>,
    mut home_avatar_events: EventWriter<HomeAvatarLoadResult>,
) {
    while let Ok(result) = home_avatar_channel.receiver.try_recv() {
        home_avatar_events.send(result);
    }
}

fn handle_home_avatar_load_result(
    mut events: EventReader<HomeAvatarLoadResult>,
    mut images: ResMut<Assets<Image>>,
    mut home_avatar: ResMut<HomeAvatarResource>,
) {
    for event in events.read() {
        let Some(ref bytes) = event.bytes else { continue };
        if let Ok(handle) = load_avatar_from_bytes(bytes, &mut images) {
            home_avatar.handle = Some(handle);
        }
    }
}

fn update_home_avatar_display(
    home_avatar: Res<HomeAvatarResource>,
    mut avatar_query: Query<&mut ImageNode, With<HomeAvatarPreview>>,
) {
    if !home_avatar.is_changed() {
        return;
    }
    let Some(ref handle) = home_avatar.handle else { return };
    for mut image_node in &mut avatar_query {
        *image_node = ImageNode::new(handle.clone());
    }
}

fn cleanup_home_ui(
    mut commands: Commands,
    query: Query<Entity, With<HomeScreen>>,
    music_query: Query<Entity, With<HomeMusic>>,
    mut home_avatar: ResMut<HomeAvatarResource>,
) {
    home_avatar.handle = None;
    for entity in &music_query {
        commands.entity(entity).despawn();
    }
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
