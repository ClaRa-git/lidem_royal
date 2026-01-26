use super::AppState;
use bevy::prelude::*;

#[derive(Component)]
struct ArenaScreen;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Arena), setup_camera)
            .add_systems(OnEnter(AppState::Arena), setup_arena)
            .add_systems(OnExit(AppState::Arena), cleanup_arena);
    }
}

fn setup_camera(mut commands: Commands) {
    // Caméra 2D centrée sur l'arène
    commands.spawn((Camera2d, ArenaScreen));
}

fn setup_arena(mut commands: Commands, asset_server: Res<AssetServer>, windows: Query<&Window>) {
    let bg_handle = asset_server.load("ui/image.png");

    // Récupérer la taille de la fenêtre
    let window = windows.single();
    let window_width = window.width();
    let window_height = window.height();

    // Sprite background qui remplit toute la fenêtre
    commands.spawn((
        Sprite {
            image: bg_handle,
            custom_size: Some(Vec2::new(window_width, window_height)),
            color: Color::WHITE,
            ..Default::default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        ArenaScreen,
    ));

}

fn cleanup_arena(mut commands: Commands, query: Query<Entity, With<ArenaScreen>>) {
    for ent in &query {
        commands.entity(ent).despawn_recursive();
    }
}
