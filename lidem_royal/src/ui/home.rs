use super::{AppState, LoggedUser};
use crate::client::session;
use crate::ui::components::navbar::spawn_navbar;
use bevy::prelude::*;

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Home), setup_home_ui)
            .add_systems(
                Update,
                (
                    handle_logout_button,
                    handle_settings_button,
                    handle_play_button,
                )
                    .run_if(in_state(AppState::Home)),
            )
            .add_systems(OnExit(AppState::Home), cleanup_home_ui);
    }
}

#[derive(Component)]
struct HomeScreen;

#[derive(Component)]
struct LogoutButton;

#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct SettingsButton;

/// Marqueur pour la musique d'intro (en boucle sur la page Home).
#[derive(Component)]
struct HomeMusic;

type LogoutButtonQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Interaction, &'static mut BackgroundColor),
    (Changed<Interaction>, With<LogoutButton>),
>;

fn setup_home_ui(
    mut commands: Commands,
    logged_user: Res<LoggedUser>,
    asset_server: Res<AssetServer>,
) {
    let font: Handle<Font> = asset_server.load("fonts/Bungee-Regular.ttf");

    commands.spawn((Camera2d, HomeScreen));



    // 🎵 Musique d'intro
    let music_handle = asset_server.load("sounds/music_intro.mp3");
    commands.spawn((
        AudioPlayer::new(music_handle),
        PlaybackSettings::LOOP,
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

            // ───── HEADER ─────
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(60.0),
                    ..default()
                })
                .with_children(|content| {
                    content.spawn((
                        Text::new(format!("Logged as: {}", logged_user.username)),
                        TextFont {
                            font: font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(20.0),
                            top: Val::Px(15.0),
                            ..default()
                        },
                    ));

                    content
                        .spawn((
                            Button,
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(20.0),
                                top: Val::Px(10.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
                            LogoutButton,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Text::new("Déconnexion"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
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
                            height: Val::Percent(50.0),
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
                                height: Val::Percent(4.0),
                                aspect_ratio: Some(260.0 / 50.0),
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
                            ));
                        });
                });

            // ───── NAVBAR ─────
            spawn_navbar(parent, &asset_server);
        });
}

fn handle_logout_button(
    mut interaction_query: LogoutButtonQuery,
    mut next_state: ResMut<NextState<AppState>>,
    mut logged_user: ResMut<LoggedUser>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                let _ = session::delete_token();
                logged_user.username.clear();
                next_state.set(AppState::Login);
            }
            Interaction::Hovered => *color = BackgroundColor(Color::srgb(0.9, 0.3, 0.3)),
            Interaction::None => *color = BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
        }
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

fn cleanup_home_ui(
    mut commands: Commands,
    query: Query<Entity, With<HomeScreen>>,
    music_query: Query<Entity, With<HomeMusic>>,
) {
    // Arrêter la musique d'intro
    for entity in &music_query {
        commands.entity(entity).despawn();
    }
    // Nettoyer les entités de la page Home
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
