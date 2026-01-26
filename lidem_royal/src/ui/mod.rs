mod home;
mod loading;
mod login;
pub mod components;

use bevy::prelude::*;
use home::HomePlugin;
use loading::LoadingPlugin;
use login::LoginPlugin;
use components::navbar::NavbarPlugin;
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    Login,
    Home,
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
                LoadingPlugin,
                LoginPlugin,
                HomePlugin,
                NavbarPlugin,
            ));
    }
}
