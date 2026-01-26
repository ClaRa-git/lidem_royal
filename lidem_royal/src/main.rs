use bevy::prelude::*;
use bevy::window::PresentMode;

mod client;
mod ui;
mod timer;

use ui::UiPlugin;
use timer::TimerPlugin;

fn main() {
    // Note: Le client se connecte au serveur via HTTP, pas besoin de DB locale
    println!("Démarrage de LIDEM Royale...");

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
        .add_plugins(UiPlugin)
        .add_plugins(TimerPlugin)
        .run();
}
