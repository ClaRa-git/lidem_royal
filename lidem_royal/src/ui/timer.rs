use bevy::prelude::*;
use super::AppState;
use rand::random; // remplacé import invalide
use crate::client::get_runtime;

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
    mut end_game_data: ResMut<super::end_game::EndGameData>,
    current_game_id: Res<super::arena::CurrentGameId>,
    logged_user: Res<super::LoggedUser>,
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
            
            // Terminer la partie dans la base de données
            let game_id = current_game_id.0.unwrap_or(1);
            let token = logged_user.token.clone(); // LoggedUser.token is String
            
            // Simuler les résultats de la partie (à remplacer par la vraie logique)
            let is_victory = random::<bool>(); // utilise rand::random
            let duration = 180; // 3 minutes
            
            end_game_data.is_victory = is_victory;
            
            let rt = crate::client::get_runtime();
            rt.spawn(async move {
                let result = crate::client::network::complete_game(
                    game_id,
                    &token,
                    is_victory,
                    duration,
                ).await;
                
                match result {
                    Ok(_) => println!("✓ Partie {} terminée", game_id),
                    Err(e) => eprintln!("❌ Erreur lors de la fin de partie: {}", e),
                }
            });
            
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
