mod end_game;
mod home;
mod loading;
mod login;
mod arena;
mod shop;

use bevy::prelude::*;
use end_game::EndGamePlugin;
use home::HomePlugin;
use loading::LoadingPlugin;
use login::LoginPlugin;
use arena::ArenaPlugin;
use shop::ShopPlugin;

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
}

/// Resource pour stocker le user connecté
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
                LoadingPlugin,
                LoginPlugin,
                HomePlugin,
                EndGamePlugin,
                ArenaPlugin,
                ShopPlugin,
            ));
    }
}
