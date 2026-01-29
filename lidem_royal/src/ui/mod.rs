pub mod arena;
mod end_game;
mod home;
mod loading;
mod login;
pub mod profile;
mod shop;
mod settings;
mod timer;
pub mod components;
mod game;

mod collection; // Collections de cartes
pub mod card_detail; // Détail d'une carte

use bevy::prelude::*;
use arena::ArenaPlugin;
use end_game::EndGamePlugin;
use home::HomePlugin;
use loading::LoadingPlugin;
use login::LoginPlugin;
use shop::ShopPlugin;
use settings::SettingsPlugin;
use timer::TimerPlugin;
use collection::CollectionPlugin;
use card_detail::CardDetailPlugin;

use components::navbar::NavbarPlugin;

/// États de l'application
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    Login,
    Home,
    EndGame,
    Arena,
    Shop,
    Settings,
    Navbar,
    Collection,
    CardDetail,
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
                CollectionPlugin,
                CardDetailPlugin,
            ));
    }
}
