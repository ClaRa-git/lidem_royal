use bevy::prelude::*;
use bevy::asset::LoadedFolder;

/// UI asset cache to keep static assets loaded and avoid re-loading spikes.
#[derive(Resource)]
pub struct UiAssetCache {
    pub font: Handle<Font>,
    pub login_bg: Handle<Image>,
    pub logo: Handle<Image>,
    pub user_icon: Handle<Image>,
    pub pwd_icon: Handle<Image>,
    pub register_button: Handle<Image>,
    pub login_button: Handle<Image>,
    pub soldat_folder: Handle<LoadedFolder>,
}

impl UiAssetCache {
    pub fn load(asset_server: &AssetServer) -> Self {
        Self {
            font: asset_server.load("fonts/Bungee-Regular.ttf"),
            login_bg: asset_server.load("ui/login_page/bg_login.png"),
            logo: asset_server.load("ui/logo.png"),
            user_icon: asset_server.load("ui/login_page/user_icon.png"),
            pwd_icon: asset_server.load("ui/login_page/pwd_icon.png"),
            register_button: asset_server.load("ui/login_page/button1-removebg-preview.png"),
            login_button: asset_server.load("ui/login_page/button2-removebg-preview.png"),
            soldat_folder: asset_server.load_folder("images/characters/SOLDAT"),
        }
    }

    pub fn is_loaded(&self, asset_server: &AssetServer) -> bool {
        asset_server.is_loaded_with_dependencies(self.font.id())
            && asset_server.is_loaded_with_dependencies(self.login_bg.id())
            && asset_server.is_loaded_with_dependencies(self.logo.id())
            && asset_server.is_loaded_with_dependencies(self.user_icon.id())
            && asset_server.is_loaded_with_dependencies(self.pwd_icon.id())
            && asset_server.is_loaded_with_dependencies(self.register_button.id())
            && asset_server.is_loaded_with_dependencies(self.login_button.id())
            && asset_server.is_loaded_with_dependencies(self.soldat_folder.id())
    }
}
