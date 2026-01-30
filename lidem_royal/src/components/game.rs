use bevy::prelude::*;
use crate::components::{card::DeckCard, elixir::ElixirBar};
use crate::client::game_data::GameData;

#[derive(Resource)]
pub struct Deck {
    pub cards: Vec<DeckCard>, // Full deck of 8 cards
}

#[derive(Resource)]
pub struct Hand {
    pub cards: Vec<DeckCard>, // currently playable 4 cards
}

/*
pub fn play_card_system(
    mut interaction_query: Query<
        (&Interaction, &DeckCard, &mut BorderColor),
        Changed<Interaction>,
    >,
    mut elixir_query: Query<&mut ElixirBar>,
) {
    for (interaction, card, mut border_color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                let card_cost = (card.id + 1) as f32;

                if let Ok(mut elixir) = elixir_query.get_single_mut() {
                    if elixir.current >= card_cost {
                        elixir.current -= card_cost;
                        info!("Played card {} (cost: {})", card.id, card_cost);

                        // Visual feedback - green border
                        *border_color = BorderColor(Color::srgb(0.2, 1.0, 0.2));
                    } else {
                        warn!("Not enough elixir! Need {}, have {}", card_cost, elixir.current);
                        // Visual feedback - red border
                        *border_color = BorderColor(Color::srgb(1.0, 0.2, 0.2));
                    }
                }
            }
            Interaction::Hovered => {
                // Yellow/gold border on hover
                *border_color = BorderColor(Color::srgb(1.0, 0.9, 0.3));
            }
            Interaction::None => {
                // Reset to original gold border
                *border_color = BorderColor(Color::srgb(0.8, 0.6, 0.2));
            }
        }
    }
}

*/

use bevy::prelude::AssetServer;

pub fn play_card_system(
    mut interaction_query: Query<(&Interaction, &mut DeckCard, &mut BorderColor, Option<&mut ImageNode>), Changed<Interaction>>,
    mut elixir_query: Query<&mut ElixirBar>,
    mut hand: ResMut<Hand>,
    _deck: Res<Deck>,
    asset_server: Res<AssetServer>,
    game_data: Option<Res<GameData>>,
) {
    for (interaction, mut card, mut border_color, image_opt) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                let card_cost = (card.id + 1) as f32;

                if let Ok(mut elixir) = elixir_query.get_single_mut() {
                    // Check time-based cooldown
                    if !card.is_ready() {
                        warn!("Card {} is on cooldown", card.id);
                        *border_color = BorderColor(Color::srgb(0.4, 0.4, 0.4));
                        continue;
                    }

                    // Check elixir-based block
                    if let Some(target) = card.blocked_until_elixir {
                        if elixir.current < target {
                            warn!("Card {} blocked until {} elixir", card.id, target);
                            *border_color = BorderColor(Color::srgb(0.4, 0.4, 0.4));
                            continue;
                        }
                    }

                    if elixir.current >= card_cost {
                        // Deduct elixir
                        elixir.current -= card_cost;

                        info!("Played card {} (cost: {})", card.id, card_cost);
                        *border_color = BorderColor(Color::srgb(0.2, 1.0, 0.2));

                        // Rotate hand/deck and replace UI slot with next card from deck (if any)
                        if let Some(pos) = hand.cards.iter().position(|c| c.id == card.id) {
                            // create a replacement card (allow duplicates) from the shared CardData list
                            let cards_list: Vec<super::deck_battle::CardData> = if let Some(game_data) = game_data.as_ref() {
                                if game_data.is_loaded() {
                                    game_data.cache().get_all_cards()
                                        .iter()
                                        .map(|c| super::deck_battle::CardData {
                                            id: c.id as usize,
                                            name: c.label.clone(),
                                            cost: c.elixir_cost as f32,
                                            troop_id: c.icon_path.clone().unwrap_or_else(|| c.label.to_lowercase().replace(' ', "_")),
                                        })
                                        .collect()
                                } else {
                                    super::deck_battle::CardData::get_test_cards()
                                }
                            } else {
                                super::deck_battle::CardData::get_test_cards()
                            };

                            let new_idx = fastrand::usize(..cards_list.len());
                            let new_card = &cards_list[new_idx];
                            let replacement = DeckCard::new(new_card.id);

                            // replace hand slot with the new card
                            if pos < hand.cards.len() {
                                hand.cards[pos] = replacement.clone();
                            } else {
                                hand.cards.push(replacement.clone());
                            }

                            // update the clicked entity's DeckCard and image to show new card
                            card.id = new_card.id;
                            // start a time-based cooldown for the played slot (visualized by overlay)
                            card.start_cooldown(5.0);
                            if let Some(mut image) = image_opt {
                                image.image = asset_server.load(format!("cards/{}.png", new_card.troop_id));
                            }
                        }

                        // Apply elixir-based block: find a card in hand with cost == card_cost - 1
                        let target_cost = (card_cost - 1.0).max(0.0) as i32;
                        if target_cost > 0 {
                            for c in hand.cards.iter_mut() {
                                let c_cost = (c.id + 1) as i32;
                                if c_cost == target_cost {
                                    c.blocked_until_elixir = Some(target_cost as f32);
                                    info!("Blocking card {} until {} elixir", c.id, target_cost);
                                    break;
                                }
                            }
                        }
                    } else {
                        warn!(
                            "Not enough elixir! Need {}, have {}",
                            card_cost, elixir.current
                        );
                        *border_color = BorderColor(Color::srgb(1.0, 0.2, 0.2));
                    }
                }
            }
            Interaction::Hovered => {
                *border_color = BorderColor(Color::srgb(1.0, 0.9, 0.3));
            }
            Interaction::None => {
                *border_color = BorderColor(Color::srgb(0.8, 0.6, 0.2));
            }
        }
    }
}



pub fn cooldown_visual_system(
    time: Res<Time>,
    mut cards: Query<&mut DeckCard>,
    mut overlays: Query<(&mut Node, &mut Visibility)>,
){
    for mut card in &mut cards {
        let cooldown_ui = card.cooldown_ui;
        if let Some(timer) = card.cooldown.as_mut() {
            timer.tick(time.delta());

            if let Some(overlay_entity)  = cooldown_ui {
                if let Ok((mut node, mut visibility)) = overlays.get_mut(overlay_entity) {
                    *visibility = Visibility::Visible;

                    let remaining =
                    1.0 - timer.elapsed_secs() / timer.duration().as_secs_f32();

                    node.height = Val::Percent(remaining.clamp(0.0, 1.0)* 100.0);
                }
            }
            if timer.finished() {
                card.cooldown = None;

                if let Some(overlay_entity) = card.cooldown_ui {
                    if let Ok((_, mut visibility)) = overlays.get_mut(overlay_entity){
                        *visibility = Visibility::Hidden;
                    }
                }
            }
        }
    }
}
