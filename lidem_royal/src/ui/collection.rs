use super::AppState;
use crate::constants::BACKGROUND_DIRECTORY;
use bevy::prelude::*;

pub struct CollectionPlugin;

impl Plugin for CollectionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Collection), setup_collection_ui)
            .add_systems(OnExit(AppState::Collection), cleanup_collection_ui);
    }
}

// Gestion des interactions du bouton Retour
#[derive(Component)]
struct CollectionScreen;


//
fn setup_collection_ui(mut commands: Commands, window_query: Query<&Window>, asset_server: Res<AssetServer>) {
    //Récupération de la taille de la fenêtre pour adapter le background
    let window = window_query.single();
    let is_mobile = window.width() < 600.0;
    let is_tablet = window.width() >= 600.0 && window.width() < 900.0;
    let is_pc = window.width() >= 900.0;
    
    let image_name = if is_mobile {
        //Mobile
        "background-vertical-9_16e.png"
    } else if is_tablet {
        //Tablette
        "background-vertical-9_16e.png"
    } else {
        //PC
        "background.png"
    };
    
    // Construction du chemin complet du background avec BACKGROUND_DIRECTORY
    let image_path = format!("{}{}", BACKGROUND_DIRECTORY, image_name);

    // Spawn du background
    commands.spawn((
        ImageNode {
            image: asset_server.load(&image_path),
            ..default()
        },
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        CollectionScreen,
    ));
    
    // Caméra pour l'UI
    commands.spawn((Camera2d, CollectionScreen));

}


// Permet de nettoyer l'UI de la collection
fn cleanup_collection_ui(mut commands: Commands, query: Query<Entity, With<CollectionScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}