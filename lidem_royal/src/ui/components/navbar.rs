use bevy::prelude::*;
use crate::ui::AppState;

pub struct NavbarPlugin;

impl Plugin for NavbarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NavbarState>()
            .add_systems(Update, (navbar_interactions, update_navbar_visuals));
    }
}
/* Infos */
//Pour générer une navbar : 
// .with_children(|parent| {spawn_navbar(parent, &asset_server);});
//
//                          ATTENTION
//
// Lors du clic sur un bouton, on change l'état sélectionné de la route .
// Donc si plusieurs boutons ont la meme route , en cliquant sur l'un ou l'autre ,
// les différents boutons seront mis en surbrillance.  Les chemins doivent donc être uniques
// pour chaque bouton afin d'avoir une navbar opérationelle.




/* ---------- CONFIG COULEURS ---------- */

const NAV_COLOR_IDLE: Color     = Color::NONE; // couleur du background par défaut
const NAV_COLOR_HOVER: Color    = Color::srgba(0.0, 0.0, 0.0, 0.25); // assombrit la navbar
const NAV_COLOR_SELECTED: Color = Color::srgba(1.0, 1.0, 1.0, 0.18); // éclaircit la navbar


/* ---------- COMPONENTS ---------- */

#[derive(Component)]
pub struct NavbarRoot;

#[derive(Component)]
pub struct NavButton {
    pub target_state: AppState,
}

/* ---------- RESOURCE ---------- */

#[derive(Resource)]


pub struct NavbarState {
    pub selected: AppState,
}

impl Default for NavbarState {
    fn default() -> Self {
        Self {
            selected: AppState::Home, 
        }
    }
}

/* ---------- SPAWN NAVBAR ---------- */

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
            BackgroundColor(Color::srgb(0.286, 0.408, 0.580)),
            BorderRadius {
                top_left: Val::Px(18.0),
                top_right: Val::Px(18.0),
                ..default()
            },
            NavbarRoot,
        ))
        //Ici pour changer le chemin pour chaques boutons
        .with_children(|navbar| {
            let font = asset_server.load("fonts/Bungee-Regular.ttf");
            spawn_button(navbar, asset_server, &font, "images/icons/chest.png", "Shop", AppState::Shop);
            spawn_button(navbar, asset_server, &font, "images/icons/swords.png", "Accueil", AppState::Home);
            spawn_button(navbar, asset_server, &font, "images/icons/cards.png", "Decks", AppState::Collection);
            spawn_button(navbar, asset_server, &font, "images/icons/gears.png", "Paramètres", AppState::Settings);
        });
}

fn spawn_button(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    font: &Handle<Font>,
    icon_path: &str,
    label: &str,
    state: AppState,
) {
    parent
        .spawn((
            Button ,
            Node {
                width: Val::Percent(24.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            BackgroundColor(NAV_COLOR_IDLE),
            NavButton { target_state: state },
        ))
        .with_children(|b| {
            b.spawn((
                ImageNode::new(asset_server.load(icon_path)),
                Node {
                    height: Val::Percent(65.0),
                    aspect_ratio: Some(1.0),
                    ..default()
                },
            ));

            b.spawn((
                Text::new(label),
                TextFont { 
                    font: font.clone(),
                    font_size: 14.0, 
                    ..default() 
                },
                TextColor(Color::WHITE),
            ));
        });
}

/* ---------- INTERACTIONS (clic) ---------- */

fn navbar_interactions(
    mut interaction_query: Query<
        (&Interaction, &NavButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut navbar_state: ResMut<NavbarState>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, button) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            navbar_state.selected = button.target_state.clone();
            next_state.set(button.target_state.clone());
        }
    }
}

/* ---------- MISE À JOUR VISUELLE ---------- */

fn update_navbar_visuals(
    navbar_state: Res<NavbarState>,
    mut buttons: Query<(&NavButton, &Interaction, &mut BackgroundColor)>,
) {
    for (button, interaction, mut color) in &mut buttons {
        if button.target_state == navbar_state.selected {
            *color = BackgroundColor(NAV_COLOR_SELECTED);
        } else if *interaction == Interaction::Hovered {
            *color = BackgroundColor(NAV_COLOR_HOVER);
        } else {
            *color = BackgroundColor(NAV_COLOR_IDLE);
        }
    }
}
