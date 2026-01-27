mod arena;
mod end_game;
mod home;
mod loading;
mod login;
mod settings;
mod timer;
pub mod components;
mod collection; // Collections de cartes

use bevy::prelude::*;
use arena::ArenaPlugin;
use end_game::EndGamePlugin;
use home::HomePlugin;
use loading::LoadingPlugin;
use login::LoginPlugin;
use settings::SettingsPlugin;
use timer::TimerPlugin;
use collection::CollectionPlugin;


use components::navbar::NavbarPlugin;
pub use end_game::EndGameData;

/// États de l'application
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    Login,
    Home,
    EndGame,
    Arena,
    Settings,
    Navbar,
    Collection
}

#[derive(Resource, Default)]
pub struct LoggedUser {
    pub username: String,
    pub avatar_path: String,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<LoggedUser>()
            .add_plugins((
                LoadingPlugin,
                LoginPlugin,
                HomePlugin,
                EndGamePlugin,
                ArenaPlugin,
                SettingsPlugin,
                TimerPlugin,
                NavbarPlugin,
                CollectionPlugin,
            ));
    }
}
