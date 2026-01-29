use super::AppState;
use crate::client::network::Card;
use crate::constants::BACKGROUND_DIRECTORY;
use bevy::prelude::*;
use bevy::window::WindowResized;

pub struct CardDetailPlugin;

impl Plugin for CardDetailPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedCard>()
            .add_systems(OnEnter(AppState::CardDetail), setup_card_detail_ui)
            .add_systems(Update, (back_button_system, update_background).run_if(in_state(AppState::CardDetail)))
            .add_systems(OnExit(AppState::CardDetail), cleanup_card_detail_ui);
    }
}

// ==================== Resources ====================

/// Resource to store the selected card for detail view
#[derive(Resource, Default)]
pub struct SelectedCard {
    pub card: Option<Card>,
    pub is_owned: bool,
}

// ==================== Components ====================

#[derive(Component)]
struct CardDetailScreen;

#[derive(Component)]
struct CardDetailBackground;

#[derive(Component)]
struct BackButton;

// ==================== Systems ====================

fn setup_card_detail_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    selected_card: Res<SelectedCard>,
    window_query: Query<&Window>,
) {
    let window = window_query.single();
    let is_mobile = window.width() < 600.0;
    let is_tablet = window.width() >= 600.0 && window.width() < 900.0;
    
    let bg_image = if is_mobile || is_tablet {
        "background-vertical-9_16e.png"
    } else {
        "background.png"
    };

    // Camera
    commands.spawn((Camera2d, CardDetailScreen));

    // Root container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                ..default()
            },
            CardDetailScreen,
        ))
        .with_children(|parent| {
            // Background
            parent.spawn((
                ImageNode {
                    image: asset_server.load(format!("{}{}", BACKGROUND_DIRECTORY, bg_image)),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                CardDetailBackground,
            ));

            // Back button
            parent
                .spawn((
                    Button,
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(20.0),
                        left: Val::Px(20.0),
                        width: Val::Px(50.0),
                        height: Val::Px(50.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                    BorderRadius::all(Val::Px(25.0)),
                    BackButton,
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("<"),
                        TextFont {
                            font: asset_server.load("fonts/Bungee-Regular.ttf"),
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            // Main content container
            parent
                .spawn((
                    Node {
                        width: Val::Percent(90.0),
                        max_width: Val::Px(600.0),
                        height: Val::Percent(90.0),
                        margin: UiRect::top(Val::Px(70.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::new(Val::Px(15.0), Val::Px(15.0), Val::Px(15.0), Val::Px(15.0)),
                        row_gap: Val::Px(10.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.05, 0.1, 0.9)),
                    BorderRadius::all(Val::Px(20.0)),
                ))
                .with_children(|content| {
                    if let Some(ref card) = selected_card.card {
                        spawn_card_detail_content(content, &asset_server, card, selected_card.is_owned);
                    } else {
                        // No card selected
                        content.spawn((
                            Text::new("Aucune carte sélectionnée"),
                            TextFont {
                                font: asset_server.load("fonts/Roboto-Regular.ttf"),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    }
                });
        });
}

fn spawn_card_detail_content(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    card: &Card,
    is_owned: bool,
) {
    let rarity_color = match card.rarity.as_str() {
        "Legendary" => Color::srgb(1.0, 0.84, 0.0),
        "Epic" => Color::srgb(0.6, 0.2, 0.8),
        "Rare" => Color::srgb(0.2, 0.6, 1.0),
        _ => Color::srgb(0.6, 0.6, 0.6),
    };

    let rarity_text = match card.rarity.as_str() {
        "Legendary" => "LEGENDAIRE",
        "Epic" => "EPIQUE",
        "Rare" => "RARE",
        _ => "COMMUNE",
    };

    let opacity = if is_owned { 1.0 } else { 0.6 };

    // Card name
    parent.spawn((
        Text::new(&card.label),
        TextFont {
            font: asset_server.load("fonts/Bungee-Regular.ttf"),
            font_size: 32.0,
            ..default()
        },
        TextColor(Color::srgba(1.0, 1.0, 1.0, opacity)),
    ));

    // Rarity badge
    parent
        .spawn((
            Node {
                padding: UiRect::new(Val::Px(15.0), Val::Px(15.0), Val::Px(5.0), Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(rarity_color.with_alpha(0.3)),
            BorderRadius::all(Val::Px(10.0)),
        ))
        .with_children(|badge| {
            badge.spawn((
                Text::new(rarity_text),
                TextFont {
                    font: asset_server.load("fonts/Bungee-Regular.ttf"),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(rarity_color),
            ));
        });

    // Card image container
    parent
        .spawn((
            Node {
                width: Val::Px(220.0),
                height: Val::Px(300.0),
                border: UiRect::all(Val::Px(4.0)),
                overflow: Overflow::clip(),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, opacity)),
            BorderColor(rarity_color.with_alpha(opacity)),
            BorderRadius::all(Val::Px(15.0)),
        ))
        .with_children(|img_container| {
            if let Some(ref path) = card.icon_path {
                img_container.spawn((
                    ImageNode {
                        image: asset_server.load(path),
                        ..default()
                    },
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                ));
            }

            // Lock overlay for unowned cards
            if !is_owned {
                img_container.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
                )).with_children(|overlay| {
                    overlay.spawn((
                        ImageNode {
                            image: asset_server.load("images/icons/padlock.png"),
                            ..default()
                        },
                        Node {
                            width: Val::Px(64.0),
                            height: Val::Px(64.0),
                            ..default()
                        },
                    ));
                });
            }
        });

    // Stats container
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceEvenly,
                padding: UiRect::all(Val::Px(15.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
            BorderRadius::all(Val::Px(10.0)),
        ))
        .with_children(|stats| {
            // HP stat
            spawn_stat_item(stats, asset_server, "PV", card.health.unwrap_or(0), Color::srgb(1.0, 0.3, 0.3));
            
            // Attack stat
            spawn_stat_item(stats, asset_server, "ATK", card.damage.unwrap_or(0), Color::srgb(1.0, 0.6, 0.2));
            
            // Elixir cost
            spawn_stat_item(stats, asset_server, "Elixir", card.elixir_cost, Color::srgb(0.4, 0.6, 1.0));
        });

    // Card info section (type, range, speed, etc.)
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(15.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.2)),
            BorderRadius::all(Val::Px(10.0)),
        ))
        .with_children(|info_container| {
            // Type de carte
            let type_text = match card.card_type.as_str() {
                "Troop" => "Type: Troupe",
                "Combattant" => "Type: Combattant",
                "Building" => "Type: Batiment",
                "Spell" => "Type: Sort",
                _ => &format!("Type: {}", card.card_type),
            };
            info_container.spawn((
                Text::new(type_text),
                TextFont {
                    font: asset_server.load("fonts/Roboto-Regular.ttf"),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
            ));
            
            // Portée (si disponible)
            if let Some(range) = card.range {
                info_container.spawn((
                    Text::new(format!("Portée: {:.1}", range)),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
                ));
            }
            
            // Vitesse de mouvement (si disponible)
            if let Some(speed) = card.movement_speed {
                info_container.spawn((
                    Text::new(format!("Vitesse: {:.1}", speed)),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
                ));
            }
            
            // Vitesse d'attaque (si disponible)
            if let Some(atk_speed) = card.attack_speed {
                info_container.spawn((
                    Text::new(format!("Vitesse d'attaque: {:.2}s", atk_speed)),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
                ));
            }
            
            // Durée de vie (si disponible - pour les sorts/bâtiments)
            if let Some(life_time) = card.life_time {
                info_container.spawn((
                    Text::new(format!("Duree de vie: {:.1}s", life_time)),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
                ));
            }
            
            // Rayon d'effet (si disponible - pour les sorts)
            if let Some(radius) = card.radius {
                info_container.spawn((
                    Text::new(format!("Rayon: {:.1}", radius)),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
                ));
            }
            
            // Niveau actuel
            info_container.spawn((
                Text::new(format!("Niveau: {}", card.level)),
                TextFont {
                    font: asset_server.load("fonts/Roboto-Regular.ttf"),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
            ));
            
            // Niveau max
            info_container.spawn((
                Text::new(format!("Niveau max: {}", card.max_level)),
                TextFont {
                    font: asset_server.load("fonts/Roboto-Regular.ttf"),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgba(0.9, 0.9, 0.9, 0.9)),
            ));
        });

    // Ownership status
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(15.0)),
                margin: UiRect::top(Val::Px(10.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(if is_owned {
                Color::srgba(0.2, 0.7, 0.3, 0.5)
            } else {
                Color::srgba(0.7, 0.2, 0.2, 0.5)
            }),
            BorderRadius::all(Val::Px(10.0)),
        ))
        .with_children(|status| {
            status.spawn((
                Text::new(if is_owned { "Carte possedee" } else { "Carte non acquise" }),
                TextFont {
                    font: asset_server.load("fonts/Bungee-Regular.ttf"),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(if is_owned {
                    Color::srgb(0.3, 1.0, 0.4)
                } else {
                    Color::srgb(1.0, 0.5, 0.5)
                }),
            ));
        });
}

fn spawn_stat_item(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    label: &str,
    value: i32,
    color: Color,
) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.0),
                padding: UiRect::horizontal(Val::Px(15.0)),
                ..default()
            },
        ))
        .with_children(|stat| {
            // Label
            stat.spawn((
                Text::new(label),
                TextFont {
                    font: asset_server.load("fonts/Bungee-Regular.ttf"),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(color),
            ));

            // Value
            stat.spawn((
                Text::new(value.to_string()),
                TextFont {
                    font: asset_server.load("fonts/Bungee-Regular.ttf"),
                    font_size: 32.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn back_button_system(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<BackButton>),
    >,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                next_state.set(AppState::Collection);
            }
            Interaction::Hovered => {
                *bg_color = BackgroundColor(Color::srgba(0.2, 0.2, 0.3, 0.8));
            }
            Interaction::None => {
                *bg_color = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6));
            }
        }
    }
}

fn update_background(
    mut resize_events: EventReader<WindowResized>,
    window_query: Query<&Window>,
    mut bg_query: Query<&mut ImageNode, With<CardDetailBackground>>,
    asset_server: Res<AssetServer>,
) {
    let Some(_) = resize_events.read().last() else {
        return;
    };

    let window = window_query.single();
    let is_mobile = window.width() < 600.0;
    let is_tablet = window.width() >= 600.0 && window.width() < 900.0;
    
    let image_name = if is_mobile || is_tablet {
        "background-vertical-9_16e.png"
    } else {
        "background.png"
    };
    
    let image_path = format!("{}{}", BACKGROUND_DIRECTORY, image_name);
    
    for mut bg in &mut bg_query {
        let new_image = asset_server.load(&image_path);
        if bg.image.id() != new_image.id() {
            bg.image = new_image;
        }
    }
}

fn cleanup_card_detail_ui(
    mut commands: Commands,
    query: Query<Entity, With<CardDetailScreen>>,
) {
    for entity in query.iter() {
        commands.entity(entity).try_despawn_recursive();
    }
}
