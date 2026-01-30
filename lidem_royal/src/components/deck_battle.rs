use bevy::prelude::*;
use crate::components::{card::DeckCard, elixir::{ElixirBar, ElixirText}, game::{Deck, Hand}};
use crate::client::game_data::GameData;
use bevy::hierarchy::Parent;
use crate::ui::arena::ArenaScreen;


#[derive(Component)]
pub struct DeckUI;

#[derive(Component)]
pub struct ElixirBarUI;

// Card data structure (used by deck UI)
pub struct CardData {
    pub id: usize,
    pub name: String,
    pub cost: f32,
    pub troop_id: String,
}

impl CardData {
    pub fn get_test_cards() -> Vec<Self> {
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

// Card image constant removed — using `CardData` entries for image paths.

#[derive(Component)]
pub struct CooldownOverlay;

pub fn setup_deck_ui(mut commands: Commands, asset_server: Res<AssetServer>, game_data: Option<Res<GameData>>) {
    // Prefer server-provided cards (from cache) when available
    let cards: Vec<CardData> = if let Some(game_data) = game_data.as_ref() {
        if game_data.is_loaded() {
            game_data.cache().get_owned_cards()
                .into_iter()
                .map(|c| CardData {
                    id: c.id as usize,
                    name: c.label.clone(),
                    cost: c.elixir_cost as f32,
                    troop_id: c.icon_path.clone().unwrap_or_else(|| c.label.to_lowercase().replace(' ', "_")),
                })
                .collect()
        } else {
            CardData::get_test_cards()
        }
    } else {
        CardData::get_test_cards()
    };

    // Parent container for the deck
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
            // Deck background image centered (fixed size to avoid scaling on large screens)
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(500.0), // fixed width
                    height: Val::Px(250.0), // fixed height
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                ImageNode { image: asset_server.load("images/backgrounds/DeckBackground.png"), ..default() },
                ZIndex(0),
            ));

            // Card frames on top of the background
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(150.0),
                        position_type: PositionType::Absolute,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(20.0),
                        ..default()
                    },
                    ZIndex(1),
                ))
                .with_children(|cards_parent| {
                    // Spawn 4 cards
                    for card_data in cards.iter() {
                        cards_parent
                            .spawn((
                                Button,
                                Node {
                                    width: Val::Px(80.0),
                                    height: Val::Px(90.0),
                                    border: UiRect::all(Val::Px(3.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BorderColor(Color::srgb(0.8, 0.6, 0.2)),
                                BackgroundColor(Color::srgb(0.15, 0.15, 0.2)),
                                DeckCard::new(card_data.id),
                            ))
                            .with_children(|card| {
                                // === TROOP IMAGE (background - full size) ===
                                card.spawn((
                                    ImageNode { image: asset_server.load(format!("troops/{}.png", card_data.troop_id)), ..default() },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                ));

                                // === PLACEHOLDER IMAGE (overlay with frame) ===
                                card.spawn((
                                    ImageNode { image: asset_server.load("cards/placeholder.png"), ..default() },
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
                                    Text::new(card_data.name.clone()),
                                    TextFont {
                                        font_size: 8.0,
                                        ..default()
                                    },
                                    TextColor(Color::BLACK),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: Val::Px(20.0),
                                        left: Val::Px(25.0),
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                ));
                            });
                    }
                });
        });

    // Initialize Deck and Hand resources so game systems can access them
    // Create a deck with one card per image and an initial hand of up to 4 cards
    let cards_list = if let Some(game_data) = game_data.as_ref() {
        if game_data.is_loaded() {
            game_data.cache().get_all_cards()
                .iter()
                .map(|c| DeckCard::new(c.id as usize))
                .collect()
        } else {
            CardData::get_test_cards().iter().map(|c| DeckCard::new(c.id)).collect()
        }
    } else {
        CardData::get_test_cards().iter().map(|c| DeckCard::new(c.id)).collect()
    };
    let mut all_cards: Vec<DeckCard> = cards_list;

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
    card: &CardData,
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
        DeckCard::new(card.id),
        ImageNode { image: asset_server.load(format!("cards/{}.png", card.troop_id)), ..default() },
    ));

    card_ec.with_children(|child| {
        // Spawn cooldown overlay as child (will be matched by Parent in systems)
        child.spawn((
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
        child.spawn((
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
                Text::new(format!("{}", card.id + 1)),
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
    game_data: Option<Res<GameData>>,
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
                        let cards_list: Vec<CardData> = if let Some(game_data) = game_data.as_ref() {
                            if game_data.is_loaded() {
                                game_data.cache().get_all_cards()
                                    .iter()
                                    .map(|c| CardData {
                                        id: c.id as usize,
                                        name: c.label.clone(),
                                        cost: c.elixir_cost as f32,
                                        troop_id: c.icon_path.clone().unwrap_or_else(|| c.label.to_lowercase().replace(' ', "_")),
                                    })
                                    .collect()
                            } else {
                                CardData::get_test_cards()
                            }
                        } else {
                            CardData::get_test_cards()
                        };

                        let new_idx = fastrand::usize(..cards_list.len());
                        let new_card = &cards_list[new_idx];
                        card.id = new_card.id;
                        if let Some(mut image) = image_opt {
                            image.image = asset_server.load(format!("cards/{}.png", new_card.troop_id));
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

// Bind overlay entities to their parent `DeckCard` so systems can show/hide cooldown UI
pub fn bind_overlays_to_cards(
    mut cards: Query<&mut DeckCard>,
    overlays: Query<(Entity, &Parent), With<CooldownOverlay>>,
) {
    for (ov_ent, parent) in overlays.iter() {
        if let Ok(mut card) = cards.get_mut(parent.get()) {
            card.cooldown_ui = Some(ov_ent);
        }
    }
}
