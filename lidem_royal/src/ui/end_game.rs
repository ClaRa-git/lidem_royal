use bevy::prelude::*;

/// Plugin gérant l'écran de fin de partie (victoire)
pub struct EndGamePlugin;

impl Plugin for EndGamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EndGameData>()
            .add_systems(OnEnter(super::AppState::EndGame), setup_end_game_ui)
            .add_systems(
                Update,
                (handle_replay_button, handle_lobby_button).run_if(in_state(super::AppState::EndGame)),
            )
            .add_systems(OnExit(super::AppState::EndGame), cleanup_end_game_ui);
    }
}

// THEME STYLE - VICTOIRE

// Couleurs style Clash Royale / Toy
const TEXT_WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
const TEXT_GOLD: Color = Color::srgb(1.0, 0.85, 0.35);

// Badge trophées vert (victoire)
const TROPHY_GREEN_BG: Color = Color::srgb(0.55, 0.82, 0.28);
const TROPHY_GREEN_DARK: Color = Color::srgb(0.42, 0.68, 0.18);

// Badge trophées rouge (défaite)
const TROPHY_RED_BG: Color = Color::srgb(0.85, 0.35, 0.30);
const TROPHY_RED_DARK: Color = Color::srgb(0.70, 0.25, 0.20);

// Panneau récompenses bleu
const REWARD_PANEL_BG: Color = Color::srgb(0.25, 0.55, 0.78);
const REWARD_PANEL_BORDER: Color = Color::srgb(0.35, 0.65, 0.88);
const REWARD_PANEL_INNER: Color = Color::srgb(0.20, 0.48, 0.72);

/// Composant marquant l'écran de fin de partie
#[derive(Component)]
struct EndGameScreen;

/// Composant pour le bouton Rejouer
#[derive(Component)]
struct ReplayButton;

/// Composant pour le bouton Lobby
#[derive(Component)]
struct LobbyButton;

/// Resource pour stocker les données de fin de partie
#[derive(Resource)]
pub struct EndGameData {
    pub is_victory: bool,
    pub trophies_gained: i32,
    pub chests_won: u32,
    pub coins_won: u32,
}

impl Default for EndGameData {
    fn default() -> Self {
        Self {
            is_victory: true,
            trophies_gained: 31,
            chests_won: 2,
            coins_won: 50,
        }
    }
}

fn setup_end_game_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    end_game_data: Res<EndGameData>,
) {
    let font = asset_server.load("fonts/Roboto-Regular.ttf");


    commands.spawn((Camera2d, EndGameScreen));

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            ..default()
        },
        ImageNode {
            image: asset_server.load("ui/end_game_page/background_end_game.png"),
            image_mode: bevy::ui::widget::NodeImageMode::Stretch,
            ..default()
        },
        ZIndex(0),
        EndGameScreen,
    ));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                padding: UiRect::top(Val::Percent(5.0)),
                ..default()
            },
            ZIndex(1),
            EndGameScreen,
        ))
        .with_children(|parent| {
          
            let title_image = if end_game_data.is_victory {
                asset_server.load("ui/end_game_page/victory.png")
            } else {
                asset_server.load("ui/end_game_page/defeat.png")
            };
            parent.spawn((
                Node {
                    width: Val::Px(340.0),
                    height: Val::Px(100.0),
                    margin: UiRect::bottom(Val::Px(0.0)),
                    ..default()
                },
                ImageNode::new(title_image),
            ));

            // ============================================
            // COURONNE (petite, au-dessus du badge)
            // ============================================
            parent.spawn((
                Node {
                    width: Val::Px(90.0),
                    height: Val::Px(70.0),
                    margin: UiRect::bottom(Val::Px(-15.0)), // Overlap sur le badge
                    ..default()
                },
                ImageNode::new(asset_server.load("images/icons/crown.png")),
                ZIndex(2),
            ));

            // ============================================
            // BADGE TROPHÉES (vert si victoire, rouge si défaite)
            // ============================================
            let (trophy_text, badge_bg, badge_border) = if end_game_data.is_victory {
                (
                    format!("+ {} TROPHÉES", end_game_data.trophies_gained),
                    TROPHY_GREEN_BG,
                    TROPHY_GREEN_DARK,
                )
            } else {
                (
                    format!("- {} TROPHÉES", end_game_data.trophies_gained / 2),
                    TROPHY_RED_BG,
                    TROPHY_RED_DARK,
                )
            };

            parent
                .spawn((
                    Node {
                        padding: UiRect::all(Val::Px(4.0)),
                        margin: UiRect::bottom(Val::Px(15.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(badge_border),
                    BorderRadius::all(Val::Px(22.0)),
                ))
                .with_children(|parent| {
                    parent
                        .spawn((
                            Node {
                                padding: UiRect::new(
                                    Val::Px(35.0),
                                    Val::Px(35.0),
                                    Val::Px(8.0),
                                    Val::Px(8.0),
                                ),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(badge_bg),
                            BorderRadius::all(Val::Px(18.0)),
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new(trophy_text),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 22.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                            ));
                        });
                });

            // ============================================
            // IMAGE CENTRALE - Trophée + Coffres + Pièces
            // (sur plateforme LEGO colorée)
            // ============================================
            parent.spawn((
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(220.0),
                    margin: UiRect::bottom(Val::Px(20.0)),
                    ..default()
                },
                ImageNode::new(asset_server.load("ui/end_game_page/end_reward.png")),
            ));

            // ============================================
            // PANNEAU "COFFRES GAGNÉS"
            // ============================================
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(4.0)),
                        margin: UiRect::bottom(Val::Px(30.0)),
                        ..default()
                    },
                    BackgroundColor(REWARD_PANEL_BORDER),
                    BorderRadius::all(Val::Px(18.0)),
                ))
                .with_children(|parent| {
                    parent
                        .spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                padding: UiRect::new(
                                    Val::Px(25.0),
                                    Val::Px(25.0),
                                    Val::Px(12.0),
                                    Val::Px(15.0),
                                ),
                                ..default()
                            },
                            BackgroundColor(REWARD_PANEL_BG),
                            BorderRadius::all(Val::Px(14.0)),
                        ))
                        .with_children(|parent| {
                            // Titre "coffres gagnés"
                            parent.spawn((
                                Text::new("coffres gagnés"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                                Node {
                                    margin: UiRect::bottom(Val::Px(10.0)),
                                    ..default()
                                },
                            ));

                            // Ligne des récompenses
                            parent
                                .spawn((
                                    Node {
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(25.0),
                                        padding: UiRect::new(
                                            Val::Px(15.0),
                                            Val::Px(15.0),
                                            Val::Px(8.0),
                                            Val::Px(8.0),
                                        ),
                                        ..default()
                                    },
                                    BackgroundColor(REWARD_PANEL_INNER),
                                    BorderRadius::all(Val::Px(12.0)),
                                ))
                                .with_children(|parent| {
                                    // Récompenses réduites en cas de défaite
                                    let (chests, coins) = if end_game_data.is_victory {
                                        (end_game_data.chests_won, end_game_data.coins_won)
                                    } else {
                                        // En cas de défaite: pas de coffres, 1/4 des pièces
                                        (0, end_game_data.coins_won / 4)
                                    };

                                    // Coffres gagnés
                                    spawn_reward_item(
                                        parent,
                                        &asset_server,
                                        font.clone(),
                                        "images/icons/chest.png",
                                        chests,
                                    );

                                    // Pièces gagnées
                                    spawn_reward_item(
                                        parent,
                                        &asset_server,
                                        font.clone(),
                                        "images/icons/cooks.png",
                                        coins,
                                    );
                                });
                        });
                });

            // ============================================
            // BOUTONS (Rejouer / Menu principal)
            // ============================================
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(15.0),
                    ..default()
                })
                .with_children(|parent| {
                    // Bouton Rejouer (bleu/rouge)
                    parent
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(200.0),
                                height: Val::Px(70.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            ImageNode {
                                image: asset_server.load("ui/end_game_page/replay_button.png"),
                                image_mode: bevy::ui::widget::NodeImageMode::Stretch,
                                ..default()
                            },
                            ReplayButton,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("Rejouer"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                                Node {
                                    margin: UiRect::right(Val::Px(50.0)),
                                    ..default()
                                },
                            ));
                        });

                    // Bouton Lobby (jaune/vert)
                    parent
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(200.0),
                                height: Val::Px(70.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            ImageNode {
                                image: asset_server.load("ui/end_game_page/lobby_button.png"),
                                image_mode: bevy::ui::widget::NodeImageMode::Stretch,
                                ..default()
                            },
                            LobbyButton,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("Lobby"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                                Node {
                                    margin: UiRect::right(Val::Px(50.0)),
                                    ..default()
                                },
                            ));
                        });
                });
        });
}

fn spawn_reward_item(
    parent: &mut ChildBuilder,
    asset_server: &AssetServer,
    font: Handle<Font>,
    icon_path: &str,
    count: u32,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|parent| {
            // Icône (coffre ou pièce)
            parent.spawn((
                Node {
                    width: Val::Px(35.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                ImageNode::new(asset_server.load(icon_path)),
            ));

            // Nombre
            parent.spawn((
                Text::new(count.to_string()),
                TextFont {
                    font,
                    font_size: 26.0,
                    ..default()
                },
                TextColor(TEXT_GOLD),
            ));
        });
}

// ===================================
// BUTTONS HANDLERS
// ===================================

type ReplayButtonQuery<'w, 's> =
    Query<'w, 's, &'static Interaction, (Changed<Interaction>, With<ReplayButton>)>;

type LobbyButtonQuery<'w, 's> =
    Query<'w, 's, &'static Interaction, (Changed<Interaction>, With<LobbyButton>)>;

fn handle_replay_button(
    mut interaction_query: ReplayButtonQuery,
    mut next_state: ResMut<NextState<super::AppState>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            println!("[END_GAME] Rejouer cliqué - Relance d'une nouvelle partie");
            // Retour à l'arène pour relancer une partie
            next_state.set(super::AppState::Arena);
        }
    }
}

fn handle_lobby_button(
    mut interaction_query: LobbyButtonQuery,
    mut next_state: ResMut<NextState<super::AppState>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            println!("[END_GAME] Lobby cliqué");
            next_state.set(super::AppState::Home);
        }
    }
}

fn cleanup_end_game_ui(mut commands: Commands, query: Query<Entity, With<EndGameScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
