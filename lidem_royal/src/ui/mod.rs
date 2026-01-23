mod home;
mod loading;
mod login;

use bevy::prelude::*;
use home::HomePlugin;
use loading::LoadingPlugin;
use login::LoginPlugin;

/// États de l'application
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,
    Login,
    Home,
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
            .add_plugins((LoadingPlugin, LoginPlugin, HomePlugin));
    }
}
