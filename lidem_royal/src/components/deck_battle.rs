use bevy::prelude::*;
use crate::components::{card::DeckCard, elixir::{ElixirBar, ElixirText}};
use crate::ui::arena::ArenaScreen;

#[derive(Component)]
pub struct DeckUI;

#[derive(Component)]
pub struct ElixirBarUI;

pub fn setup_deck_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    let card_images = vec![
        "cards/DogCard.png",
        "cards/SolderCard.png",
        "cards/DogCard.png",
        "cards/SolderCard.png",
    ];

    // Deck container at bottom of screen
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(150.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),
            DeckUI,
            ArenaScreen,
        ))
        .with_children(|parent| {
            // Spawn 4 cards
            for i in 0..4 {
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
                        DeckCard { id: i },
                        ImageNode {
                            image: asset_server.load(card_images[i]),
                            ..default()
                        },
                    ))
                    .with_children(|card| {
                        // Card cost badge (bottom right)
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
                            .with_children(|badge|{
                                badge.spawn((
                                    Text::new(format!("{}", i + 1)),
                                    TextFont{
                                        font_size: 20.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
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
                bottom: Val::Px(150.0),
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