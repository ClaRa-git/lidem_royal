use bevy::prelude::*;
use bevy::input::keyboard::KeyboardInput;

// 1. La donnée du joueur 
#[derive(Resource)]
pub struct UserProfile {
    pub pseudo: String,
    pub avatar_color: Color,
}

// 2. Les états pour changer de page
#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum AppState {
    #[default]
    MainMenu,
    ProfilePage,
}

#[derive(Component)]
struct ProfileButton; 
#[derive(Component)]
struct ProfileMenuUI; 
#[derive(Component)]
struct EditablePseudo;
#[derive(Component)]
struct PseudoDisplay;
#[derive(Component)]
struct AvatarButton;
#[derive(Component)]
struct ColorPicker;
#[derive(Component)]
struct ColorOption(Color);
#[derive(Component)]
struct BackToMenuButton;

pub struct ProfilePlugin;

impl Plugin for ProfilePlugin {
    fn build(&self, app: &mut App) {
        app
            .init_state::<AppState>()
            .insert_resource(UserProfile {
                pseudo: "Joueur 1".to_string(),
                avatar_color: Color::srgb(0.0, 0.5, 1.0), 
            })
            .add_systems(Startup, setup_access_button)
            .add_systems(Update, (
                button_click_system.run_if(in_state(AppState::MainMenu)),
                update_pseudo_display, // ← Système pour mettre à jour le pseudo
                update_avatar_button_color, // ← Système pour mettre à jour la couleur du bouton
            ))
            .add_systems(OnEnter(AppState::ProfilePage), setup_profile_menu)
            .add_systems(Update, (
                toggle_color_picker,
                select_color,
                text_input_system, 
                back_button_system
            ).run_if(in_state(AppState::ProfilePage)))
            .add_systems(OnExit(AppState::ProfilePage), cleanup_menu);
    }
}

fn setup_access_button(mut commands: Commands, profile: Res<UserProfile>) {
    // Le bouton de profil
    commands.spawn((
        Button,
        Node {
            width: Val::Px(60.0),
            height: Val::Px(60.0),
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            border: UiRect::all(Val::Px(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(profile.avatar_color),
        BorderColor(Color::WHITE),
        BorderRadius::all(Val::Px(10.0)),
        ProfileButton,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("👤"), 
            TextFont { font_size: 30.0, ..default() },
        ));
    });

    // Le pseudo affiché en dessous
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(75.0),
            left: Val::Px(10.0),
            ..default()
        },
        Text::new(&profile.pseudo),
        TextFont { font_size: 16.0, ..default() },
        TextColor(Color::srgb(1.0, 0.8, 0.0)),
        PseudoDisplay,
    ));
}

// Système pour mettre à jour le pseudo sous le bouton
fn update_pseudo_display(
    profile: Res<UserProfile>,
    mut query: Query<&mut Text, With<PseudoDisplay>>,
) {
    if profile.is_changed() {
        for mut text in &mut query {
            **text = profile.pseudo.clone();
        }
    }
}

// Système pour mettre à jour la couleur du bouton de profil
fn update_avatar_button_color(
    profile: Res<UserProfile>,
    mut query: Query<&mut BackgroundColor, With<ProfileButton>>,
) {
    if profile.is_changed() {
        for mut bg_color in &mut query {
            *bg_color = BackgroundColor(profile.avatar_color);
        }
    }
}

fn button_click_system(
    mut next_state: ResMut<NextState<AppState>>,
    interaction_query: Query<&Interaction, (Changed<Interaction>, With<ProfileButton>)>,
) {
    for interaction in &interaction_query {
        if *interaction == Interaction::Pressed {
            next_state.set(AppState::ProfilePage);
        }
    }
}

fn setup_profile_menu(mut commands: Commands, profile: Res<UserProfile>) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(20.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.95)),
        ProfileMenuUI,
    )).with_children(|parent| {
        
        parent.spawn((
            Text::new("MON PROFIL"),
            TextFont { font_size: 60.0, ..default() },
            TextColor(Color::WHITE),
        ));

        // Avatar
        parent.spawn((
            Button,
            Node {
                width: Val::Px(150.0),
                height: Val::Px(150.0),
                border: UiRect::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(profile.avatar_color),
            BorderColor(Color::WHITE),
            BorderRadius::all(Val::Percent(50.0)),
            AvatarButton,
        ));
        parent.spawn((Text::new("Clique sur le rond pour changer"), TextColor(Color::srgb(0.7, 0.7, 0.7))));

        // Pseudo
        parent.spawn((
            Text::new(format!("Pseudo: {}", profile.pseudo)), 
            TextFont { font_size: 40.0, ..default() },
            TextColor(Color::srgb(1.0, 0.8, 0.0)), 
            EditablePseudo,
        ));
        parent.spawn((Text::new("Tape au clavier pour modifier"), TextColor(Color::srgb(0.7, 0.7, 0.7))));

        // Bouton Retour
        parent.spawn((
            Button,
            Node {
                width: Val::Px(200.0),
                height: Val::Px(50.0),
                margin: UiRect::top(Val::Px(50.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.7, 0.3)),
            BorderRadius::all(Val::Px(10.0)),
            BackToMenuButton,
        )).with_children(|btn| {
            btn.spawn((Text::new("VALIDER"), TextFont { font_size: 30.0, ..default() }));
        });
    });
}

// Système pour afficher/masquer le sélecteur de couleurs
fn toggle_color_picker(
    mut commands: Commands,
    interaction_query: Query<(&Interaction, Entity), (Changed<Interaction>, With<AvatarButton>)>,
    picker_query: Query<Entity, With<ColorPicker>>,
) {
    for (interaction, avatar_entity) in &interaction_query {
        if *interaction == Interaction::Pressed {
            if let Ok(picker_entity) = picker_query.get_single() {
                commands.entity(picker_entity).despawn_recursive();
            } else {
                // Sinon on le crée
                let colors = vec![
                    Color::srgb(1.0, 0.2, 0.2),   // Rouge
                    Color::srgb(0.2, 0.8, 0.2),   // Vert
                    Color::srgb(0.2, 0.5, 1.0),   // Bleu
                    Color::srgb(1.0, 0.8, 0.2),   // Jaune
                    Color::srgb(0.8, 0.2, 0.8),   // Violet
                    Color::srgb(1.0, 0.5, 0.0),   // Orange
                    Color::srgb(0.2, 0.9, 0.9),   // Cyan
                    Color::srgb(0.9, 0.4, 0.6),   // Rose
                ];

                commands.entity(avatar_entity).with_children(|parent| {
                    parent.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(160.0), // En dessous du rond (150px + marge)
                            left: Val::Px(-75.0), // Centré par rapport au rond
                            width: Val::Px(300.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(10.0),
                            row_gap: Val::Px(10.0),
                            padding: UiRect::all(Val::Px(10.0)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.9)),
                        BorderRadius::all(Val::Px(10.0)),
                        ColorPicker,
                    )).with_children(|picker| {
                        for color in colors {
                            picker.spawn((
                                Button,
                                Node {
                                    width: Val::Px(50.0),
                                    height: Val::Px(50.0),
                                    border: UiRect::all(Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(color),
                                BorderColor(Color::WHITE),
                                BorderRadius::all(Val::Percent(50.0)),
                                ColorOption(color),
                            ));
                        }
                    });
                });
            }
        }
    }
}

// Système pour sélectionner une couleur
fn select_color(
    mut commands: Commands,
    mut profile: ResMut<UserProfile>,
    interaction_query: Query<(&Interaction, &ColorOption), (Changed<Interaction>, With<Button>)>,
    mut avatar_query: Query<&mut BackgroundColor, With<AvatarButton>>,
    picker_query: Query<Entity, With<ColorPicker>>,
) {
    for (interaction, color_option) in &interaction_query {
        if *interaction == Interaction::Pressed {
            // On met à jour la couleur du profil
            profile.avatar_color = color_option.0;
            
            // On met à jour la couleur de l'avatar
            for mut bg_color in &mut avatar_query {
                *bg_color = BackgroundColor(color_option.0);
            }
            
            // On ferme le picker
            if let Ok(picker_entity) = picker_query.get_single() {
                commands.entity(picker_entity).despawn_recursive();
            }
        }
    }
}

// Système pour taper au clavier
fn text_input_system(
    mut char_evr: EventReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut profile: ResMut<UserProfile>,
    mut query: Query<&mut Text, With<EditablePseudo>>,
) {
    let mut changed = false;

    // Gestion de l'effacement
    if keys.just_pressed(KeyCode::Backspace) {
        profile.pseudo.pop();
        changed = true;
    }

    // Gestion de l'écriture
    for ev in char_evr.read() {
        if let bevy::input::keyboard::Key::Character(ref s) = ev.logical_key {
            if ev.state.is_pressed() {
                for c in s.chars() {
                    if !c.is_control() && profile.pseudo.len() < 15 {
                        profile.pseudo.push(c);
                        changed = true;
                    }
                }
            }
        }
    }

    // Mise à jour
    if changed {
        for mut text in &mut query {
            **text = format!("Pseudo: {}", profile.pseudo);
        }
    }
}

fn back_button_system(
    mut next_state: ResMut<NextState<AppState>>,
    query: Query<&Interaction, (Changed<Interaction>, With<BackToMenuButton>)>,
) {
    for interaction in &query {
        if *interaction == Interaction::Pressed {
            next_state.set(AppState::MainMenu);
        }
    }
}

fn cleanup_menu(mut commands: Commands, query: Query<Entity, With<ProfileMenuUI>>) {
    for entity in &query {
        commands.entity(entity).despawn_recursive();
    }
}