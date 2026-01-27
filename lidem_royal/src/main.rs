use bevy::prelude::*;
use bevy::window::PresentMode;

mod client;
mod ui;

use ui::UiPlugin;
mod components;

use components::{
    deck_battle::{setup_deck_ui, setup_elixir_bar},
    elixir::elixir_regen_system,
    game::play_card_system,
};

// Constantes pour la clarté
const MOBILE_WIDTH: f32 = 480.0;
const MOBILE_HEIGHT: f32 = 900.0;
const DESKTOP_WIDTH: f32 = 1280.0;
const DESKTOP_HEIGHT: f32 = 720.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "LIDEM Royale Proto".into(),
                resolution: (MOBILE_WIDTH, MOBILE_HEIGHT).into(),
                resizable: true,
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (setup_deck_ui, setup_elixir_bar))
        .add_systems(Update, (elixir_regen_system, play_card_system))
        .add_plugins(UiPlugin)
        .run();
}
