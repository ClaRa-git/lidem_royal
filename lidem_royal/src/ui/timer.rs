use bevy::prelude::*;
use super::AppState;

#[derive(Resource)]
pub struct CombatManager {
    pub timer: Timer,
    pub active: bool,
}

#[derive(Component)]
struct TimerText;

#[derive(Component)]
struct TimerUI;

pub struct TimerPlugin;

impl Plugin for TimerPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(CombatManager {
                timer: Timer::from_seconds(180.0, TimerMode::Once),
                active: false,
            })
            .add_systems(OnEnter(AppState::Arena), setup_timer_ui)
            .add_systems(OnExit(AppState::Arena), cleanup_timer_ui)
            .add_systems(Update, (update_timer, start_timer_debug).run_if(in_state(AppState::Arena)));
    }
}

fn setup_timer_ui(mut commands: Commands, mut manager: ResMut<CombatManager>) {
    // Réinitialisation complète du timer pour une nouvelle partie
    manager.timer = Timer::from_seconds(180.0, TimerMode::Once);
    manager.active = true;
    
    println!("[TIMER] Timer réinitialisé pour une nouvelle partie");

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            padding: UiRect::all(Val::Px(10.0)),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        BorderColor(Color::WHITE),
        BorderRadius::all(Val::Px(10.0)),
        TimerUI,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("03:00"),
            TextFont {
                font_size: 35.0,
                ..default()
            },
            TextColor(Color::WHITE),
            TimerText,
        ));
    });
}

fn cleanup_timer_ui(mut commands: Commands, query: Query<Entity, With<TimerUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}


fn update_timer(
    time: Res<Time>,
    mut manager: ResMut<CombatManager>,
    mut query: Query<(&mut Text, &mut TextColor), With<TimerText>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if !manager.active { return; }

    manager.timer.tick(time.delta());
    let remaining = manager.timer.remaining_secs();

    let minutes = (remaining / 60.0) as u32;
    let seconds = (remaining % 60.0) as u32;

    for (mut text, mut color) in &mut query {
        if manager.timer.finished() {
            **text = "FIN".to_string();
            color.0 = Color::srgb(1.0, 0.0, 0.0);
            manager.active = false;
            
            // Transition vers l'écran de fin de partie
            next_state.set(AppState::EndGame);
        } else {
            **text = format!("{:02}:{:02}", minutes, seconds);

            if remaining <= 10.0 {
                let alpha = (time.elapsed_secs() * 15.0).sin().abs();
                color.0 = Color::srgba(1.0, 0.0, 0.0, alpha);
            } else if remaining <= 60.0 {
                color.0 = Color::srgb(1.0, 0.0, 0.0);
            } else {
                color.0 = Color::WHITE;
            }
        }
    }
}

fn start_timer_debug(
    keys: Res<ButtonInput<KeyCode>>,
    mut manager: ResMut<CombatManager>,
    mut query: Query<&mut Text, With<TimerText>>,
) {
    // ESPACE : Lancer
    if keys.just_pressed(KeyCode::Space) {
        manager.active = true;
    }

    // R : RESET
    if keys.just_pressed(KeyCode::KeyR) {
        manager.timer.reset();
        manager.active = false;

        for mut text in &mut query {
            **text = "03:00".to_string();
        }
    }
}
