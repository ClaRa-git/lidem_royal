mod end_game;
mod home;
mod loading;
mod login;
mod arena;
pub mod components;

use bevy::prelude::*;
use end_game::EndGamePlugin;
use home::HomePlugin;
use loading::LoadingPlugin;
use login::LoginPlugin;
use arena::ArenaPlugin;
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
    Navbar
}

#[derive(Resource, Default)]
pub struct LoggedUser {
    pub username: String,
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .init_resource::<LoggedUser>()
            .add_plugins((
                ArenaPlugin,
                LoadingPlugin,
                LoginPlugin,
                HomePlugin,
                NavbarPlugin,
                EndGamePlugin,
            ));
    }
}
