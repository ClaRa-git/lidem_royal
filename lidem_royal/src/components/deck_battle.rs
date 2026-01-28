use bevy::prelude::*;
use bevy::time::{Timer, TimerMode};
use crate::components::{card::DeckCard, elixir::{ElixirBar, ElixirText}};

#[derive(Component)]
pub struct DeckUI;

#[derive(Component)]
pub struct ElixirBarUI;

pub const CARD_IMAGES: [&str; 4] = [
    "cards/DogCard.png",
    "cards/UnicornCard.png",
    "cards/GreenSolderCard.png",
    "cards/NormalSolderCard.png", // Example 5th card
];

pub fn setup_deck_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Parent container for the deck
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(150.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            DeckUI,
        ))
        .with_children(|parent| {
            // Deck background node (absolute, behind)
            parent.spawn((
                Node {
                    width: Val::Percent(50.0), // for example, background width for 5 cards
                    height: Val::Percent(100.0),
                    position_type: PositionType::Absolute, // removed from flex layout
                    ..default()
                },
                ImageNode {
                    image: asset_server.load("images/backgrounds/DeckBackground.png"),
                    ..default()
                },
                ZIndex(-1), // behind cards
            ));

            // **New container for cards** (inside background)
            parent
                .spawn(Node {
                    width: Val::Percent(50.0), // match background width
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|cards_parent| {
                    for i in 0..CARD_IMAGES.len() {
                        spawn_card(cards_parent, i, &asset_server);
                    }
                });
        });
}



// Helper function to spawn a card
fn spawn_card(parent: &mut ChildBuilder, id: usize, asset_server: &Res<AssetServer>) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(80.0),
                height: Val::Px(120.0),
                border: UiRect::all(Val::Px(2.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            BorderColor(Color::srgb(0.8, 0.6, 0.2)),
            BackgroundColor(Color::WHITE),
            DeckCard {
                id,
                cooldown: None,
                cooldown_ui: None,
            },
            ImageNode {
                image: asset_server.load(CARD_IMAGES[id]),
                ..default()
            },
        ))
        .with_children(|card| {
            // Card cost badge
            card.spawn((
                Node {
                    width: Val::Px(30.0),
                    height: Val::Px(30.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.8, 0.2, 0.8)),
                BorderColor(Color::BLACK),
            ))
                .with_children(|badge| {
                    badge.spawn((
                        Text::new(format!("{}", id + 1)),
                        TextFont {
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}
/*
pub fn deck_cooldown_system(
    time: Res<Time>,
    mut card_query: Query<(&mut DeckCard, &mut ImageNode)>,
    asset_server: Res<AssetServer>,
) {
    for (mut card, mut image) in &mut card_query {
        if let Some(timer) = &mut card.cooldown {
            timer.tick(time.delta());

            if timer.finished() {
                // Replace with a new card
                let new_id = fastrand::usize(..CARD_IMAGES.len());
                card.id = new_id;
                card.cooldown = None;
                image.image = asset_server.load(CARD_IMAGES[new_id]);
            }
        }
    }
}
*/

// New deck_cooldown_system
pub fn deck_cooldown_system(
    time: Res<Time>,
    mut card_query: Query<(&mut DeckCard, &mut ImageNode, &mut Children)>,
    mut node_query: Query<&mut Node>,
    asset_server: Res<AssetServer>,
) {
    for (mut card, mut image, children) in &mut card_query {
        let  cooldown_ui = card.cooldown_ui;
        if let Some(timer) = &mut card.cooldown {
            timer.tick(time.delta());

            // Update cooldown overlay size
            if let Some(cooldown_entity) = cooldown_ui {
                if let Ok(mut overlay) = node_query.get_mut(cooldown_entity) {
                    let percent = (timer.elapsed_secs() / timer.duration().as_secs_f32())
                        .clamp(0.0, 1.0);
                    overlay.width = Val::Percent((1.0 - percent) * 100.0); // Shrink horizontally
                }
            }
            if timer.finished() {
                card.cooldown = None;
            }
        }
    }
}

pub fn setup_elixir_bar(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(40.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(150.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.9)),
            ElixirBarUI,
        ))
        .with_children(|parent| {
            // Elixir fill bar
            parent.spawn((
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(20.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.8, 0.2, 0.8)),
                BorderColor(Color::BLACK),
                ElixirBar {
                    current: 10.0,
                    max: 10.0,
                },
            ));

            // Elixir text
            parent.spawn((
                Text::new("10/10"),
                TextFont { font_size: 20.0, ..default() },
                TextColor(Color::WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ElixirText,
            ));
        });
}
