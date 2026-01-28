use bevy::prelude::*;
use crate::components::{card::DeckCard, elixir::{ElixirBar, ElixirText}};
use crate::ui::arena::ArenaScreen;

#[derive(Component)]
pub struct DeckUI;

#[derive(Component)]
pub struct ElixirBarUI;

// Card data structure (same as in arena.rs)
struct CardData {
    id: usize,
    name: String,
    cost: f32,
    troop_id: String,
}

impl CardData {
    fn get_test_cards() -> Vec<Self> {
        vec![
            CardData {
                id: 0,
                name: "Dog".to_string(),
                cost: 1.0,
                troop_id: "dog".to_string(),
            },
            CardData {
                id: 1,
                name: "Soldier".to_string(),
                cost: 2.0,
                troop_id: "soldier".to_string(),
            },
            CardData {
                id: 2,
                name: "Dog".to_string(),
                cost: 1.0,
                troop_id: "dog".to_string(),
            },
            CardData {
                id: 3,
                name: "Soldier".to_string(),
                cost: 2.0,
                troop_id: "soldier".to_string(),
            },
        ]
    }
}

pub fn setup_deck_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    let cards = CardData::get_test_cards();

    // Deck container at bottom of screen
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(180.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(15.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.9)),
            DeckUI,
            ArenaScreen,
        ))
        .with_children(|parent| {
            // Spawn 4 cards
            for card_data in cards.iter() {
                parent
                    .spawn((
                        Button,
                        Node {
                            width: Val::Px(100.0),
                            height: Val::Px(150.0),
                            border: UiRect::all(Val::Px(3.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BorderColor(Color::srgb(0.8, 0.6, 0.2)),
                        BackgroundColor(Color::srgb(0.15, 0.15, 0.2)),
                        DeckCard { id: card_data.id },
                    ))
                    .with_children(|card| {
                        // === TROOP IMAGE (background - full size) ===
                        card.spawn((
                            ImageNode::new(asset_server.load(format!("troops/{}.png", card_data.troop_id))),
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                        ));

                        // === PLACEHOLDER IMAGE (overlay with frame) ===
                        card.spawn((
                            ImageNode::new(asset_server.load("cards/placeholder.png")),
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                        ));

                        // === ELIXIR COST TEXT (on the drop in placeholder) ===
                        card.spawn((
                            Text::new(format!("{}", card_data.cost as i32)),
                            TextFont {
                                font_size: 20.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(7.0),
                                top: Val::Px(2.0),
                                ..default()
                            },
                        ));

                        // === TROOP NAME TEXT (on yellow band in placeholder) ===
                        card.spawn((
                            Text::new(&card_data.name),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(Color::BLACK),
                            Node {
                                position_type: PositionType::Absolute,
                                bottom: Val::Px(40.0),
                                left: Val::Px(25.0),
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                        ));
                    });
            }
        });
}

pub fn setup_elixir_bar(mut commands: Commands) {
    // Elixir bar container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(40.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(200.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.15, 0.15, 0.15, 0.9)),
            ElixirBarUI,
            ArenaScreen,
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
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ElixirText,
            ));
        });
}