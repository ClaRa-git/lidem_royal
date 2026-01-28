use super::{AppState, LoggedUser};
use crate::client::asset_cache::UiAssetCache;
use crate::client::{network, session};
use bevy::{input::keyboard::KeyboardInput, prelude::*};
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::sync::OnceLock;

// ==========================
// THEME CLASH ROYALE - TOY STYLE
// ==========================

// Panel (cadre or)
const PANEL_BORDER_OUTER: Color = Color::srgb(0.95, 0.82, 0.45); // Or clair (opaque)
const PANEL_BORDER_INNER: Color = Color::srgb(0.65, 0.48, 0.22); // Or foncé (opaque)

// Fond intérieur (GLASS) -> c'est ICI qu'on gère la transparence visible
// Ajuste uniquement l'ALPHA (dernier param) entre 0.20 et 0.45 selon ton goût
const PANEL_GLASS_BG: Color = Color::srgba(0.08, 0.10, 0.14, 0.04);

// Header
const HEADER_BG: Color = Color::srgba(0.0, 0.0, 0.0, 0.20);

// Texte
const TEXT_WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
const TEXT_GOLD: Color = Color::srgb(1.0, 0.88, 0.42);
const TEXT_LIGHT: Color = Color::srgb(0.88, 0.92, 0.98);
const TEXT_PLACEHOLDER: Color = Color::srgba(0.75, 0.80, 0.88, 0.6);

// Inputs - Style toy 3D
const INPUT_BG: Color = Color::srgba(0.15, 0.18, 0.28, 0.75); // un peu transparent
const INPUT_BORDER: Color = Color::srgb(0.35, 0.42, 0.58);
const INPUT_BORDER_FOCUS: Color = Color::srgb(0.45, 0.75, 1.0);

// Radius
const RADIUS_PANEL: f32 = 32.0;
const RADIUS_HEADER: f32 = 24.0;
const RADIUS_INPUT: f32 = 20.0;

// Bordures
const BORDER_THICK: f32 = 5.0;

const PH_USER: &str = "Nom d'utilisateur";
const PH_PASS: &str = "Mot de passe";

/// Runtime Tokio global partagé pour les requêtes HTTP
static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn get_runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("http-worker")
            .enable_all()
            .build()
            .unwrap()
    })
}

/// Plugin gérant l'écran de login
pub struct LoginPlugin;

impl Plugin for LoginPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoginState>()
            .init_resource::<AuthChannel>()
            .add_event::<AuthResultEvent>()
            .add_systems(OnEnter(AppState::Login), setup_login_ui)
            .add_systems(
                Update,
                (
                    handle_login_button,
                    handle_register_button,
                    handle_text_input,
                    handle_input_click,
                    update_input_visual_state,
                    poll_auth_results,
                    handle_auth_result,
                )
                    .run_if(in_state(AppState::Login)),
            )
            .add_systems(OnExit(AppState::Login), cleanup_login_ui);
    }
}

/// Composant marquant l'écran de login
#[derive(Component)]
struct LoginScreen;

/// Composant pour identifier les champs d'input
#[derive(Component, PartialEq, Clone, Copy)]
enum InputField {
    Username,
    Password,
}

/// Composant pour le bouton de login
#[derive(Component)]
struct LoginButton;

/// Composant pour le bouton de register
#[derive(Component)]
struct RegisterButton;

/// Composant pour le message d'erreur/succès
#[derive(Component)]
struct StatusMessage;

/// Event pour résultat d'authentification
#[derive(Event)]
struct AuthResultEvent {
    success: bool,
    message: String,
    token: Option<String>,
    icon_url: Option<String>,
}

/// Composant pour le texte d'un input
#[derive(Component)]
enum InputText {
    Username,
    Password,
}

/// Resource pour stocker l'input en cours
#[derive(Resource, Default)]
struct LoginState {
    username: String,
    password: String,
    focused_field: FocusedField,
    is_loading: bool,
}

/// Resource pour le channel de résultats auth
#[derive(Resource)]
struct AuthChannel {
    sender: Sender<AuthResultEvent>,
    receiver: Receiver<AuthResultEvent>,
}

impl Default for AuthChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Default, PartialEq, Clone, Copy)]
enum FocusedField {
    #[default]
    Username,
    Password,
}

impl FocusedField {
    fn from_input_field(field: InputField) -> Self {
        match field {
            InputField::Username => FocusedField::Username,
            InputField::Password => FocusedField::Password,
        }
    }

    fn to_input_field(self) -> InputField {
        match self {
            FocusedField::Username => InputField::Username,
            FocusedField::Password => InputField::Password,
        }
    }
}

// ===================================
// UI BUILD
// ===================================

fn setup_login_ui(mut commands: Commands, asset_cache: Res<UiAssetCache>) {
    commands.insert_resource(LoginState::default());

    let font = asset_cache.font.clone();

    // Camera
    commands.spawn((Camera2d, LoginScreen));

    // Background image (cadre LEGO + décor)
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        ImageNode::new(asset_cache.login_bg.clone()),
        ZIndex(0),
        LoginScreen,
    ));

    // Root UI container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                ..default()
            },
            ZIndex(2),
            LoginScreen,
        ))
        .with_children(|parent| {
            // ==========================================================
            // SAFE AREA en % CALÉE SUR LA ZONE GRISE (grey plate)
            // (bbox approx sur bg 1365x2048 : x=[105..1215], y=[285..1304])
            // => left=7.69%, right=10.99%, top=13.91%, bottom=36.33%
            //
            // Si tu veux micro-ajuster :
            // - pour élargir vers la droite : DIMINUE SAFE_RIGHT_PCT
            // - pour élargir vers la gauche : DIMINUE SAFE_LEFT_PCT
            // - pour monter : DIMINUE SAFE_TOP_PCT
            // - pour descendre : DIMINUE SAFE_BOTTOM_PCT
            // ==========================================================
            const SAFE_LEFT_PCT: f32 = 13.7;
            const SAFE_RIGHT_PCT: f32 = 11.0;
            const SAFE_TOP_PCT: f32 = 13.9;
            const SAFE_BOTTOM_PCT: f32 = 36.3;

            parent
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(SAFE_LEFT_PCT),
                        right: Val::Percent(SAFE_RIGHT_PCT),
                        top: Val::Percent(SAFE_TOP_PCT),
                        bottom: Val::Percent(SAFE_BOTTOM_PCT),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    LoginScreen,
                ))
                .with_children(|parent| {
                    // Border layer outer (or clair)
                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(BORDER_THICK)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Stretch,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(PANEL_BORDER_OUTER),
                            BorderRadius::all(Val::Px(RADIUS_PANEL)),
                        ))
                        .with_children(|parent| {
                            // Border layer inner (or foncé)
                            parent
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(3.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Stretch,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                    BackgroundColor(PANEL_BORDER_INNER),
                                    BorderRadius::all(Val::Px(RADIUS_PANEL - 3.0)),
                                ))
                                .with_children(|parent| {
                                    // Panel principal (GLASS)
                                    parent
                                        .spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Percent(100.0),
                                                padding: UiRect::all(Val::Px(20.0)),
                                                row_gap: Val::Px(12.0),
                                                flex_direction: FlexDirection::Column,
                                                align_items: AlignItems::Stretch,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            // C'EST ICI la transparence de l'intérieur
                                            BackgroundColor(PANEL_GLASS_BG),
                                            BorderRadius::all(Val::Px(RADIUS_PANEL - 6.0)),
                                        ))
                                        .with_children(|parent| {
                                            // Logo en haut
                                            parent.spawn((
                                                Node {
                                                    width: Val::Px(140.0),
                                                    height: Val::Px(60.0),
                                                    margin: UiRect::bottom(Val::Px(8.0)),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    align_self: AlignSelf::Center,
                                                    ..default()
                                                },
                                                ImageNode::new(asset_cache.logo.clone()),
                                            ));

                                            // Header avec titre
                                            parent
                                                .spawn((
                                                    Node {
                                                        padding: UiRect::all(Val::Px(12.0)),
                                                        margin: UiRect::bottom(Val::Px(6.0)),
                                                        justify_content: JustifyContent::Center,
                                                        align_items: AlignItems::Center,
                                                        flex_direction: FlexDirection::Column,
                                                        row_gap: Val::Px(4.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(HEADER_BG),
                                                    BorderRadius::all(Val::Px(RADIUS_HEADER)),
                                                ))
                                                .with_children(|parent| {
                                                    parent.spawn((
                                                        Text::new("Connexion"),
                                                        TextFont {
                                                            font: font.clone(),
                                                            font_size: 24.0,
                                                            ..default()
                                                        },
                                                        TextColor(TEXT_GOLD),
                                                    ));
                                                });

                                            // Inputs
                                            create_input_field(
                                                parent,
                                                "USERNAME",
                                                InputText::Username,
                                                font.clone(),
                                                asset_cache.user_icon.clone(),
                                            );
                                            create_input_field(
                                                parent,
                                                "PASSWORD",
                                                InputText::Password,
                                                font.clone(),
                                                asset_cache.pwd_icon.clone(),
                                            );

                                            // Buttons
                                            parent
                                                .spawn(Node {
                                                    flex_direction: FlexDirection::Column,
                                                    row_gap: Val::Px(10.0),
                                                    margin: UiRect::top(Val::Px(8.0)),
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                })
                                                .with_children(|parent| {
                                                    spawn_login_button(
                                                        parent,
                                                        font.clone(),
                                                        asset_cache.login_button.clone(),
                                                    );
                                                    spawn_register_button(
                                                        parent,
                                                        font.clone(),
                                                        asset_cache.register_button.clone(),
                                                    );
                                                });

                                            // Status message
                                            parent.spawn((
                                                Text::new(""),
                                                TextFont {
                                                    font: font.clone(),
                                                    font_size: 13.0,
                                                    ..default()
                                                },
                                                TextColor(TEXT_LIGHT),
                                                Node {
                                                    margin: UiRect::top(Val::Px(4.0)),
                                                    ..default()
                                                },
                                                StatusMessage,
                                            ));
                                        });
                                });
                        });
                });
        });
}

fn spawn_register_button(
    parent: &mut ChildBuilder,
    font: Handle<Font>,
    button_image: Handle<Image>,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(220.0),
                height: Val::Px(78.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                position_type: PositionType::Relative,
                ..default()
            },
            ImageNode::new(button_image),
            RegisterButton,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("S'inscrire"),
                TextFont {
                    font,
                    font_size: 20.0,
                    ..default()
                },
                TextColor(TEXT_WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
        });
}

fn spawn_login_button(parent: &mut ChildBuilder, font: Handle<Font>, button_image: Handle<Image>) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(220.0),
                height: Val::Px(115.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                position_type: PositionType::Relative,
                ..default()
            },
            ImageNode::new(button_image),
            LoginButton,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Se connecter"),
                TextFont {
                    font,
                    font_size: 19.0,
                    ..default()
                },
                TextColor(TEXT_WHITE),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
        });
}

fn create_input_field(
    parent: &mut ChildBuilder,
    label: &str,
    input_type: InputText,
    font: Handle<Font>,
    icon: Handle<Image>,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new(label.to_string()),
                TextFont {
                    font: font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(TEXT_GOLD),
            ));

            let marker = match input_type {
                InputText::Username => InputField::Username,
                InputText::Password => InputField::Password,
            };

            // Shadow/border layer (léger)
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.18)),
                    BorderRadius::all(Val::Px(RADIUS_INPUT)),
                ))
                .with_children(|parent| {
                    parent
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(44.0),
                                padding: UiRect::all(Val::Px(3.0)),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(INPUT_BORDER),
                            BorderRadius::all(Val::Px(RADIUS_INPUT - 2.0)),
                            marker,
                            Interaction::default(),
                        ))
                        .with_children(|parent| {
                            parent
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        padding: UiRect::horizontal(Val::Px(12.0)),
                                        align_items: AlignItems::Center,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                    BackgroundColor(INPUT_BG),
                                    BorderRadius::all(Val::Px(RADIUS_INPUT - 5.0)),
                                ))
                                .with_children(|parent| {
                                    parent.spawn((
                                        Node {
                                            width: Val::Px(20.0),
                                            height: Val::Px(20.0),
                                            ..default()
                                        },
                                        ImageNode::new(icon),
                                    ));

                                    parent.spawn((
                                        Text::new(match input_type {
                                            InputText::Username => PH_USER,
                                            InputText::Password => PH_PASS,
                                        }),
                                        TextFont {
                                            font,
                                            font_size: 16.0,
                                            ..default()
                                        },
                                        TextColor(TEXT_PLACEHOLDER),
                                        input_type,
                                    ));
                                });
                        });
                });
        });
}

// ===================================
// INPUT FOCUS / VISUAL
// ===================================

fn handle_input_click(
    mut interaction_query: Query<(&Interaction, &InputField), Changed<Interaction>>,
    mut login_state: ResMut<LoginState>,
) {
    for (interaction, field) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            login_state.focused_field = FocusedField::from_input_field(*field);
        }
    }
}

fn update_input_visual_state(
    mut input_query: Query<(&InputField, &mut BackgroundColor)>,
    login_state: Res<LoginState>,
) {
    for (field, mut bg) in &mut input_query {
        let focused = *field == login_state.focused_field.to_input_field();
        if focused {
            *bg = BackgroundColor(INPUT_BORDER_FOCUS);
        } else {
            *bg = BackgroundColor(INPUT_BORDER);
        }
    }
}

// ===================================
// TEXT INPUT
// ===================================

fn handle_text_input(
    mut key_events: EventReader<KeyboardInput>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut login_state: ResMut<LoginState>,
    mut text_query: Query<(&mut Text, &mut TextColor, &InputText)>,
    mut last_input_time: Local<f32>,
    mut repeat_delay: Local<f32>,
) {
    const INITIAL_DELAY: f32 = 0.5;
    const REPEAT_RATE: f32 = 0.05;

    if keyboard.just_pressed(KeyCode::Tab) {
        login_state.focused_field = match login_state.focused_field {
            FocusedField::Username => FocusedField::Password,
            FocusedField::Password => FocusedField::Username,
        };
    }

    if keyboard.pressed(KeyCode::Backspace) {
        let current_time = time.elapsed_secs();

        if keyboard.just_pressed(KeyCode::Backspace) {
            *last_input_time = current_time;
            *repeat_delay = INITIAL_DELAY;
            match login_state.focused_field {
                FocusedField::Username => {
                    login_state.username.pop();
                }
                FocusedField::Password => {
                    login_state.password.pop();
                }
            }
        } else if current_time - *last_input_time > *repeat_delay {
            *last_input_time = current_time;
            *repeat_delay = REPEAT_RATE;
            match login_state.focused_field {
                FocusedField::Username => {
                    login_state.username.pop();
                }
                FocusedField::Password => {
                    login_state.password.pop();
                }
            }
        }
    }

    for event in key_events.read() {
        use bevy::input::{keyboard::Key, ButtonState};
        if event.state != ButtonState::Pressed {
            continue;
        }
        if let Key::Character(ref s) = event.logical_key {
            for c in s.chars() {
                if c.is_control() {
                    continue;
                }
                match login_state.focused_field {
                    FocusedField::Username => {
                        if login_state.username.chars().count() < 20 {
                            login_state.username.push(c);
                        }
                    }
                    FocusedField::Password => {
                        if login_state.password.chars().count() < 30 {
                            login_state.password.push(c);
                        }
                    }
                }
            }
        }
    }

    for (mut text, mut color, input_type) in &mut text_query {
        match input_type {
            InputText::Username => {
                if login_state.username.is_empty() {
                    **text = PH_USER.to_string();
                    *color = TextColor(TEXT_PLACEHOLDER);
                } else {
                    **text = login_state.username.clone();
                    *color = TextColor(TEXT_WHITE);
                }
            }
            InputText::Password => {
                if login_state.password.is_empty() {
                    **text = PH_PASS.to_string();
                    *color = TextColor(TEXT_PLACEHOLDER);
                } else {
                    let char_count = login_state.password.chars().count();
                    **text = "*".repeat(char_count);
                    *color = TextColor(TEXT_WHITE);
                }
            }
        }
    }
}

// ===================================
// BUTTONS
// ===================================

type LoginButtonQuery<'w, 's> =
    Query<'w, 's, &'static Interaction, (Changed<Interaction>, With<LoginButton>)>;

type RegisterButtonQuery<'w, 's> =
    Query<'w, 's, &'static Interaction, (Changed<Interaction>, With<RegisterButton>)>;

fn handle_login_button(
    mut interaction_query: LoginButtonQuery,
    mut login_state: ResMut<LoginState>,
    auth_channel: Res<AuthChannel>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<StatusMessage>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            if login_state.is_loading {
                return;
            }

            if login_state.username.is_empty() || login_state.password.is_empty() {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Identifiants requis".to_string();
                    *text_color = TextColor(Color::srgb(1.0, 0.4, 0.3));
                }
                return;
            }
            if login_state.username.chars().count() < 3 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Username trop court (min 3 caracteres)".to_string();
                    *text_color = TextColor(Color::srgb(1.0, 0.4, 0.3));
                }
                return;
            }
            if login_state.password.chars().count() < 6 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Mot de passe trop court (min 6 caracteres)".to_string();
                    *text_color = TextColor(Color::srgb(1.0, 0.4, 0.3));
                }
                return;
            }

            login_state.is_loading = true;

            if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                **text = "Connexion en cours...".to_string();
                *text_color = TextColor(TEXT_LIGHT);
            }

            let username = login_state.username.clone();
            let password = login_state.password.clone();

            let sender = auth_channel.sender.clone();
            let rt = get_runtime();
            rt.spawn(async move {
                let result = match network::login(username.clone(), password).await {
                    Ok(response) => AuthResultEvent {
                        success: response.success,
                        message: response.message,
                        token: response.token,
                        icon_url: response.icon_url,
                    },
                    Err(e) => AuthResultEvent {
                        success: false,
                        message: e,
                        token: None,
                        icon_url: None,
                    },
                };
                sender.send(result).ok();
            });
        }
    }
}

fn handle_register_button(
    mut interaction_query: RegisterButtonQuery,
    mut login_state: ResMut<LoginState>,
    auth_channel: Res<AuthChannel>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<StatusMessage>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            if login_state.is_loading {
                return;
            }

            if login_state.username.is_empty() || login_state.password.is_empty() {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Identifiants requis".to_string();
                    *text_color = TextColor(Color::srgb(1.0, 0.4, 0.3));
                }
                return;
            }
            if login_state.username.chars().count() < 3 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Username trop court (min 3 caracteres)".to_string();
                    *text_color = TextColor(Color::srgb(1.0, 0.4, 0.3));
                }
                return;
            }
            if login_state.password.chars().count() < 6 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Mot de passe trop court (min 6 caracteres)".to_string();
                    *text_color = TextColor(Color::srgb(1.0, 0.4, 0.3));
                }
                return;
            }

            login_state.is_loading = true;

            if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                **text = "Creation du compte...".to_string();
                *text_color = TextColor(TEXT_LIGHT);
            }

            let username = login_state.username.clone();
            let password = login_state.password.clone();

            let sender = auth_channel.sender.clone();
            let rt = get_runtime();
            rt.spawn(async move {
                let result = match network::register(username.clone(), password).await {
                    Ok(response) => AuthResultEvent {
                        success: response.success,
                        message: response.message,
                        token: response.token,
                        icon_url: response.icon_url,
                    },
                    Err(e) => AuthResultEvent {
                        success: false,
                        message: e,
                        token: None,
                        icon_url: None,
                    },
                };
                sender.send(result).ok();
            });
        }
    }
}

// ===================================
// AUTH RESULT
// ===================================

fn poll_auth_results(auth_channel: Res<AuthChannel>, mut ev_auth: EventWriter<AuthResultEvent>) {
    while let Ok(result) = auth_channel.receiver.try_recv() {
        ev_auth.send(result);
    }
}

fn handle_auth_result(
    mut events: EventReader<AuthResultEvent>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<StatusMessage>>,
    mut login_state: ResMut<LoginState>,
    mut logged_user: ResMut<LoggedUser>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for event in events.read() {
        login_state.is_loading = false;

        if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
            **text = event.message.clone();

            if event.success {
                *text_color = TextColor(Color::srgb(0.3, 1.0, 0.3));

                if let Some(ref token) = event.token {
                    if let Err(e) = session::save_token(token) {
                        println!("⚠ Erreur sauvegarde token: {}", e);
                    }
                }

                logged_user.username = login_state.username.clone();
                logged_user.avatar_path = event.icon_url.clone().unwrap_or_default();
                login_state.username.clear();
                login_state.password.clear();

                next_state.set(AppState::Home);
            } else {
                *text_color = TextColor(Color::srgb(1.0, 0.3, 0.3));
            }
        }
    }
}

// ===================================
// CLEANUP
// ===================================

fn cleanup_login_ui(mut commands: Commands, query: Query<Entity, With<LoginScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
