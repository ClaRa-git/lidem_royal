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
                handle_logout_button.run_if(in_state(AppState::Home)),
            )
            .add_systems(OnExit(AppState::Home), cleanup_home_ui);
    }
}

#[derive(Component)]
struct HomeScreen;

#[derive(Component)]
struct LogoutButton;

type LogoutButtonQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Interaction, &'static mut BackgroundColor),
    (Changed<Interaction>, With<LogoutButton>),
>;

fn setup_home_ui(mut commands: Commands, logged_user: Res<LoggedUser>, asset_server: Res<AssetServer>,) {
    // Caméra UI
    commands.spawn((Camera2d, HomeScreen));

    // ROOT plein écran
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgb(0.05, 0.06, 0.08)), // fond sombre
            HomeScreen,
        ))
        .with_children(|parent| {
            // ───── ZONE PRINCIPALE (prend tout l’espace sauf navbar) ─────
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0, // 🔥 prend toute la hauteur restante
                        ..default()
                    },
                ))
                .with_children(|content| {
                    // Texte utilisateur
                    content.spawn((
                        Text::new(format!("Logged as: {}", logged_user.username)),
                        TextFont {
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(20.0),
                            top: Val::Px(20.0),
                            ..default()
                        },
                    ));

                    // Bouton logout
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
                                TextFont {
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                });

            // ───── NAVBAR  ─────
            spawn_navbar(parent,&asset_server);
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
                // Supprimer le token
                if let Err(e) = session::delete_token() {
                    println!("⚠ Erreur suppression token: {}", e);
                } else {
                    println!("✓ Token supprimé, déconnexion");
                }

                // Réinitialiser le username
                logged_user.username.clear();

                // Retour à l'écran de login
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

fn cleanup_home_ui(mut commands: Commands, query: Query<Entity, With<HomeScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
