use bevy::prelude::*;
use bevy::time::{Timer, TimerMode};
use crate::components::{card::DeckCard, elixir::{ElixirBar, ElixirText}};
use crate::components::game::{Deck, Hand};
use bevy::hierarchy::Parent;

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

#[derive(Component)]
pub struct CooldownOverlay;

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
            // Deck background wrapper: we'll place an ImageBundle as background
            // and the card container on top so cards render inside the frame.
            parent
                .spawn((
                    Node {
                        width: Val::Percent(50.0), // background wrapper width
                        height: Val::Percent(100.0),
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                ))
                .with_children(|bg_parent| {
                    // Background image (absolute, fills wrapper)
                    bg_parent.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        ImageNode { image: asset_server.load("images/backgrounds/DeckBackground.png"), ..default() },
                        ZIndex(0),
                    ));

                    // Card container inside the wrapper (on top of background)
                    bg_parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0), // fill wrapper
                                height: Val::Percent(100.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            },
                            ZIndex(1),
                        ))
                        .with_children(|cards_parent| {
                            for i in 0..CARD_IMAGES.len() {
                                spawn_card(cards_parent, i, &asset_server);
                            }
                        });
                });
        });

    // Initialize Deck and Hand resources so game systems can access them
    // Create a deck with one card per image and an initial hand of up to 4 cards
    let mut all_cards: Vec<DeckCard> = (0..CARD_IMAGES.len()).map(|i| DeckCard::new(i)).collect();

    // Draw first 4 cards into hand and keep the rest in the deck
    let mut hand_cards: Vec<DeckCard> = Vec::new();
    for _ in 0..4 {
        if let Some(c) = all_cards.get(0).cloned() {
            hand_cards.push(c);
            all_cards.remove(0);
        }
    }

    commands.insert_resource(Deck { cards: all_cards });
    commands.insert_resource(Hand { cards: hand_cards });
}



// Helper function to spawn a card
fn spawn_card(
    parent: &mut ChildBuilder,
    id: usize,
    asset_server: &Res<AssetServer>,
) {
    let mut card_ec = parent.spawn((
        Button,
        Node {
            width: Val::Px(80.0),
            height: Val::Px(120.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(5.0)),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.8, 0.6, 0.2)),
        BackgroundColor(Color::WHITE),
        DeckCard::new(id),
        ImageNode { image: asset_server.load(CARD_IMAGES[id]), ..default() },
    ));

    card_ec.with_children(|card| {
        // Spawn cooldown overlay as child (will be matched by Parent in systems)
        card.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            Visibility::Hidden,
            CooldownOverlay,
        ));

        // Spawn cost badge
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
        .with_children(|text: &mut ChildBuilder| {
            text.spawn((
                Text::new(format!("{}", id + 1)),
                TextFont { font_size: 20.0, ..default() },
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
    mut card_query: Query<(Entity, &mut DeckCard, Option<&mut ImageNode>)>,
    asset_server: Res<AssetServer>,
    mut overlays: Query<(&Parent, &mut Node, &mut Visibility, &mut BackgroundColor), With<CooldownOverlay>>,
    elixir_query: Query<&ElixirBar>,
) {
    // get current elixir value from the single ElixirBar component if it exists
    let elixir_current = if let Ok(elixir) = elixir_query.get_single() {
        elixir.current
    } else {
        0.0
    };

    for (card_entity, mut card, image_opt) in &mut card_query {
        // If card is blocked by elixir target, update overlay based on current elixir
        if let Some(target) = card.blocked_until_elixir {
            // find overlay child for this card
            for (parent, mut node, mut vis, mut bg) in overlays.iter_mut() {
                if parent.get() == card_entity {
                    // show overlay while not enough elixir
                    if elixir_current < target {
                        *vis = Visibility::Visible;
                        // change overlay color to indicate blocked state
                        *bg = BackgroundColor(Color::srgba(0.2, 0.2, 0.8, 0.6));
                        let remaining = 1.0 - (elixir_current / target).clamp(0.0, 1.0);
                        node.height = Val::Percent(remaining * 100.0);
                    } else {
                        // enough elixir: unblock and replace card
                        *vis = Visibility::Hidden;
                        card.blocked_until_elixir = None;
                        // reset overlay color
                        *bg = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6));
                        let new_id = fastrand::usize(..CARD_IMAGES.len());
                        card.id = new_id;
                        if let Some(mut image) = image_opt {
                            image.image = asset_server.load(CARD_IMAGES[new_id]);
                        }
                    }
                    break;
                }
            }
        }

        // also handle traditional time-based cooldowns if present
        if let Some(timer) = &mut card.cooldown {
            timer.tick(time.delta());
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
