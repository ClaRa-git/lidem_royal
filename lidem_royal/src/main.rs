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

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "LIDEM Royale Proto".into(),
                resolution: (480.0, 900.0).into(),
                resizable: false,
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (setup_camera, setup_deck_ui, setup_elixir_bar))
        .add_systems(Update, (elixir_regen_system, play_card_system))
        .add_plugins(UiPlugin)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}