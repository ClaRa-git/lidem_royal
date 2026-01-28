use bevy::prelude::*;
use bevy::window::PresentMode;

mod client;
mod ui;
mod timer;
mod components;
mod constants; // Dossier de constantes utilisables dans tout le projet

use client::game_data::GameData;
use ui::UiPlugin;
use timer::TimerPlugin;
use ui::profile::ProfilePlugin;

// Constantes pour la clarté
const MOBILE_WIDTH: f32 = 480.0;
const MOBILE_HEIGHT: f32 = 900.0;
//const DESKTOP_WIDTH: f32 = 1280.0;
//const DESKTOP_HEIGHT: f32 = 720.0;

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
        .init_resource::<GameData>()
        .add_plugins(UiPlugin)
        .add_plugins(TimerPlugin)
        .add_plugins(ProfilePlugin)
        .run();
}
