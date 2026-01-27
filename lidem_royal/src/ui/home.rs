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
    commands.spawn((Camera2d, HomeScreen));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgb(0.05, 0.06, 0.08)),
            HomeScreen,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        ..default()
                    },
                ))
                .with_children(|content| {
                    content.spawn((
                        Text::new(format!("Logged as: {}", logged_user.username)),
                        TextFont { font_size: 20.0, ..default() },
                        TextColor(Color::WHITE),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(20.0),
                            top: Val::Px(20.0),
                            ..default()
                        },
                    ));

                    content
                        .spawn((
                            Button,
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(20.0),
                                top: Val::Px(20.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
                            LogoutButton,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Text::new("Déconnexion"),
                                TextFont { font_size: 16.0, ..default() },
                                TextColor(Color::WHITE),
                            ));
                        });
                });
            // Création de la navbar pour la page d'accueil
            spawn_navbar(parent, &asset_server);
        });

    commands
        .spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.0),
                top: Val::Px(70.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
            HomeScreen,
            SettingsButton,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Paramètres"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });

    // Bouton central: Aller à l'arène
    // A retirer ou modifier
    commands
        .spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                left: Val::Percent(40.0),
                top: Val::Percent(45.0),
                width: Val::Percent(20.0),
                height: Val::Px(50.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
            HomeScreen,
            PlayButton,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Aller à l'arène"),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::WHITE),
            ));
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
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.9, 0.3, 0.3));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.8, 0.2, 0.2));
            }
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

// A modifier ou retirer
fn handle_play_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<PlayButton>)>,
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

fn cleanup_home_ui(mut commands: Commands, query: Query<Entity, With<HomeScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
