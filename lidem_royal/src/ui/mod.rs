mod arena;
mod end_game;
mod home;
mod loading;
mod login;
mod arena;
mod shop;
mod settings;
mod timer;
pub mod components;


use bevy::prelude::*;
use arena::ArenaPlugin;
use end_game::EndGamePlugin;
use home::HomePlugin;
use loading::LoadingPlugin;
use login::LoginPlugin;

use arena::ArenaPlugin;
use shop::ShopPlugin;
use settings::SettingsPlugin;
use timer::TimerPlugin;



use components::navbar::NavbarPlugin;

/// États de l'application
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    Loading,
    Login,
    Home,
    EndGame,
    Arena,
    #[default]
    Shop,
    Settings,
    Navbar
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
                ShopPlugin,
                SettingsPlugin,
                TimerPlugin,
                NavbarPlugin,
            ));
    }
}
