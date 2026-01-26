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
pub fn spawn_navbar(parent: &mut ChildBuilder) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(21.0),
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::SpaceEvenly,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.09, 0.12)),
            BorderRadius {
                top_left: Val::Px(25.0),
                top_right: Val::Px(25.0),
                bottom_left: Val::Px(0.0),
                bottom_right: Val::Px(0.0),
            },
            NavbarRoot,
        ))
        .with_children(|navbar| {
            spawn_button(navbar, "🏠", AppState::Home);
            spawn_button(navbar, "🔑", AppState::Login);
            spawn_button(navbar, "⏳", AppState::Loading);
            spawn_button(navbar, "❌", AppState::Login);
        });
}

fn spawn_button(parent: &mut ChildBuilder, icon: &str, state: AppState) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(22.0),
                height: Val::Percent(70.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.15, 0.16, 0.2)),
            NavButton { target_state: state },
        ))
        .with_children(|b| {
            b.spawn(Text::new(icon));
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
