use bevy::prelude::*;
use crate::components::{card::DeckCard, elixir::ElixirBar};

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

pub fn play_card_system(
    mut interaction_query: Query<
        (&Interaction, &mut DeckCard, &mut BorderColor),
        Changed<Interaction>,
    >,
    mut elixir_query: Query<&mut ElixirBar>,
) {
    for (interaction, mut card, mut border_color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                // ❌ BLOCK if card is cooling
                if !card.is_ready() {
                    warn!("Card {} is on cooldown", card.id);
                    *border_color = BorderColor(Color::srgb(0.4, 0.4, 0.4));
                    continue;
                }

                let card_cost = (card.id + 1) as f32;

                if let Ok(mut elixir) = elixir_query.get_single_mut() {
                    if elixir.current >= card_cost {
                        elixir.current -= card_cost;

                        // ✅ START COOLDOWN
                        card.start_cooldown(5.0);

                        info!("Played card {} (cost: {})", card.id, card_cost);

                        // Green border
                        *border_color = BorderColor(Color::srgb(0.2, 1.0, 0.2));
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
