use bevy::prelude::*;
use crate::ui::AppState;

pub struct NavbarPlugin;

impl Plugin for NavbarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, navbar_interactions);
    }
}

#[derive(Component)]
pub struct NavbarRoot;

#[derive(Component)]
pub struct NavButton {
    pub target_state: AppState,
}

/// Fonction à appeler dans les écrans pour afficher la navbar
pub fn spawn_navbar(parent: &mut ChildBuilder, asset_server: &Res<AssetServer>) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(17.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::SpaceEvenly,
                align_items: AlignItems::Center,
                padding: UiRect::top(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.09, 0.12)),
            BorderRadius {
                top_left: Val::Px(18.0),
                top_right: Val::Px(18.0),
                ..default()
            },
            NavbarRoot,
        ))
        .with_children(|navbar| {
            spawn_button(
                navbar,
                asset_server,
                "images/icons/cards.png",
                "Decks",
                AppState::Home,
            );

            spawn_button(
                navbar,
                asset_server,
                "images/icons/house.png",
                "Accueil",
                AppState::Home,
            );

            spawn_button(
                navbar,
                asset_server,
                "images/icons/swords.png",
                "Combat",
                AppState::Loading,
            );

            spawn_button(
                navbar,
                asset_server,
                "images/icons/gears.png",
                "Paramètres",
                AppState::Login,
            );
        });
}


fn spawn_button(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    icon_path: &str,
    label: &str,
    state: AppState,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(24.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column, // 👈 vertical
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            NavButton { target_state: state },
        ))
        .with_children(|b| {
            // 🖼 Icône
            b.spawn((
                ImageNode::new(asset_server.load(icon_path)),
                Node {
                    height: Val::Percent(65.0), // basé sur la hauteur du bouton
                    aspect_ratio: Some(1.0),    // 👈 garde carré (Bevy 0.14+)
                    ..default()
                },
            ));

            // 📝 Texte sous l’icône
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}


fn navbar_interactions(
    mut interaction_query: Query<
        (&Interaction, &NavButton, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, button, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.35, 0.75, 0.35));
                next_state.set(button.target_state.clone());
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.25, 0.26, 0.35));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.15, 0.16, 0.2));
            }
        }
    }
}
