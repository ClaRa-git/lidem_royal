use super::{AppState, LoggedUser};
use crate::client::asset_cache::UiAssetCache;
use crate::client::{network, session};
use bevy::{input::keyboard::KeyboardInput, prelude::*};
use bevy::ui::FocusPolicy;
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
                    update_button_visual_state,
                    poll_auth_results,
                    handle_auth_result,
                    clear_status_message,
                    handle_enter_key,
                    handle_register_popup_open,
                    handle_register_popup_close,
                    handle_register_popup_confirm,
                    handle_register_input_click,
                    handle_register_text_input,
                    update_register_input_visual_state,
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

/// Composant pour la popup d'inscription
#[derive(Component)]
struct RegisterPopup;

/// Composant pour le bouton de fermeture de la popup
#[derive(Component)]
struct RegisterPopupCloseButton;

/// Composant pour le bouton de confirmation d'inscription
#[derive(Component)]
struct RegisterPopupConfirmButton;

/// Composant pour les champs de la popup
#[derive(Component, PartialEq, Clone, Copy)]
enum RegisterInputField {
    Username,
    Password,
}

/// Composant pour le texte des champs de la popup
#[derive(Component)]
enum RegisterInputText {
    Username,
    Password,
}

/// Composant pour le conteneur du message d'erreur/succès
#[derive(Component)]
struct StatusMessageContainer;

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
    message_timer: Option<f32>, // Timer pour effacer le message (en secondes)
    // Popup d'inscription
    register_popup_open: bool,
    register_username: String,
    register_password: String,
    register_focused_field: RegisterFocusedField,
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

#[derive(Default, PartialEq, Clone, Copy)]
enum RegisterFocusedField {
    #[default]
    Username,
    Password,
}

impl RegisterFocusedField {
    fn from_input_field(field: RegisterInputField) -> Self {
        match field {
            RegisterInputField::Username => RegisterFocusedField::Username,
            RegisterInputField::Password => RegisterFocusedField::Password,
        }
    }

    fn to_input_field(self) -> RegisterInputField {
        match self {
            RegisterFocusedField::Username => RegisterInputField::Username,
            RegisterFocusedField::Password => RegisterInputField::Password,
        }
    }
}

// ===================================
// UI BUILD
// ===================================

fn setup_login_ui(mut commands: Commands, asset_cache: Res<UiAssetCache>, asset_server: Res<AssetServer>) {
    commands.insert_resource(LoginState::default());

    let font = asset_cache.font.clone();

    // Camera
    commands.spawn((Camera2d, LoginScreen));

    // Image de fond globale qui couvre tout l'écran (pour les bandes noires)
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        ImageNode::new(asset_server.load("images/backgrounds/background.png")),
        ZIndex(-1),
        LoginScreen,
    ));

    // Background image (cadre LEGO + décor)
    // Conteneur pour centrer l'image et éviter l'étirement
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            ZIndex(0),
            LoginScreen,
        ))
        .with_children(|parent| {
            // Conteneur principal avec le ratio de l'image
            parent
                .spawn((
                    Node {
                        // On utilise 100% de hauteur et le ratio de l'image (1365/2048 ≈ 0.666)
                        // L'image sera centrée et ne sera pas étirée
                        height: Val::Percent(100.0),
                        aspect_ratio: Some(1365.0 / 2048.0),
                        position_type: PositionType::Relative,
                        ..default()
                    },
                ))
                .with_children(|bg_container| {
                    // Image de fond
                    bg_container.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            position_type: PositionType::Absolute,
                            ..default()
                        },
                        ImageNode::new(asset_cache.login_bg.clone()),
                    ));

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

                    bg_container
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
                            ZIndex(2),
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
                                                    row_gap: Val::Px(0.0),
                                                    margin: UiRect::top(Val::Px(-5.0)),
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
                                        });
                                });
                        });
                });
            });
        });

    // Status message avec fond (conteneur séparé au niveau racine pour être toujours visible)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Percent(5.0),
                left: Val::Percent(20.0),
                right: Val::Percent(20.0),
                min_height: Val::Px(40.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.6, 0.1, 0.1, 0.95)), // Rouge pour tester - sera transparent quand vide
            BorderRadius::all(Val::Px(12.0)),
            ZIndex(10), // Au-dessus de tout
            Visibility::Hidden, // Caché par défaut
            StatusMessageContainer,
            LoginScreen,
        ))
        .with_children(|msg_parent| {
            msg_parent.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                StatusMessage,
            ));
        });

    // Popup d'inscription
    spawn_register_popup(&mut commands, font.clone(), &asset_cache);
}

/// Crée la popup d'inscription
fn spawn_register_popup(commands: &mut Commands, font: Handle<Font>, asset_cache: &UiAssetCache) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
            FocusPolicy::Block,
            ZIndex(20),
            Visibility::Hidden,
            RegisterPopup,
            LoginScreen,
        ))
        .with_children(|overlay| {
            // Conteneur principal de la popup
            overlay
                .spawn((
                    Node {
                        width: Val::Percent(80.0),
                        max_width: Val::Px(400.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        row_gap: Val::Px(16.0),
                        ..default()
                    },
                    BackgroundColor(PANEL_BORDER_OUTER),
                    BorderRadius::all(Val::Px(RADIUS_PANEL)),
                ))
                .with_children(|panel| {
                    // Bordure intérieure
                    panel
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(3.0)),
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                            BackgroundColor(PANEL_BORDER_INNER),
                            BorderRadius::all(Val::Px(RADIUS_PANEL - 3.0)),
                        ))
                        .with_children(|inner| {
                            // Panel principal
                            inner
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(20.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Stretch,
                                        row_gap: Val::Px(12.0),
                                        ..default()
                                    },
                                    BackgroundColor(PANEL_GLASS_BG),
                                    BorderRadius::all(Val::Px(RADIUS_PANEL - 6.0)),
                                ))
                                .with_children(|content| {
                                    // Header avec titre et bouton fermer
                                    content
                                        .spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                margin: UiRect::bottom(Val::Px(10.0)),
                                                ..default()
                                            },
                                        ))
                                        .with_children(|header| {
                                            header.spawn((
                                                Text::new("Créer un compte"),
                                                TextFont {
                                                    font: font.clone(),
                                                    font_size: 22.0,
                                                    ..default()
                                                },
                                                TextColor(TEXT_GOLD),
                                            ));

                                            // Bouton fermer
                                            header
                                                .spawn((
                                                    Button,
                                                    Node {
                                                        width: Val::Px(32.0),
                                                        height: Val::Px(32.0),
                                                        justify_content: JustifyContent::Center,
                                                        align_items: AlignItems::Center,
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgba(1.0, 0.3, 0.3, 0.8)),
                                                    BorderRadius::all(Val::Px(16.0)),
                                                    RegisterPopupCloseButton,
                                                ))
                                                .with_children(|btn| {
                                                    btn.spawn((
                                                        Text::new("✕"),
                                                        TextFont {
                                                            font: font.clone(),
                                                            font_size: 18.0,
                                                            ..default()
                                                        },
                                                        TextColor(Color::WHITE),
                                                    ));
                                                });
                                        });

                                    // Champs de saisie
                                    create_register_input_field(
                                        content,
                                        "NOM D'UTILISATEUR",
                                        RegisterInputText::Username,
                                        font.clone(),
                                        asset_cache.user_icon.clone(),
                                    );
                                    create_register_input_field(
                                        content,
                                        "MOT DE PASSE",
                                        RegisterInputText::Password,
                                        font.clone(),
                                        asset_cache.pwd_icon.clone(),
                                    );

                                    // Bouton confirmer
                                    content
                                        .spawn((
                                            Button,
                                            Node {
                                                width: Val::Percent(100.0),
                                                height: Val::Px(50.0),
                                                margin: UiRect::top(Val::Px(10.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.2, 0.7, 0.3)),
                                            BorderRadius::all(Val::Px(RADIUS_INPUT)),
                                            RegisterPopupConfirmButton,
                                        ))
                                        .with_children(|btn| {
                                            btn.spawn((
                                                Text::new("S'inscrire"),
                                                TextFont {
                                                    font: font.clone(),
                                                    font_size: 18.0,
                                                    ..default()
                                                },
                                                TextColor(Color::WHITE),
                                            ));
                                        });
                                });
                        });
                });
        });
}

/// Crée un champ de saisie pour la popup d'inscription
fn create_register_input_field(
    parent: &mut ChildBuilder,
    label: &str,
    input_type: RegisterInputText,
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
                RegisterInputText::Username => RegisterInputField::Username,
                RegisterInputText::Password => RegisterInputField::Password,
            };

            // Shadow/border layer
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
                            Button,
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
                                            RegisterInputText::Username => PH_USER,
                                            RegisterInputText::Password => PH_PASS,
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

fn spawn_register_button(
    parent: &mut ChildBuilder,
    font: Handle<Font>,
    button_image: Handle<Image>,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(180.0),
                height: Val::Px(90.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                position_type: PositionType::Relative,
                // Marge négative pour remonter et réduire l'écart visuel avec le bouton du dessus
                margin: UiRect::top(Val::Px(-20.0)),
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
                    margin: UiRect::top(Val::Px(10.0)),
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
                width: Val::Px(180.0),
                height: Val::Px(90.0),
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
    // Ne pas traiter si la popup d'inscription est ouverte
    if login_state.register_popup_open {
        return;
    }
    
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

/// Système pour gérer les effets visuels des boutons (hover/pressed)
fn update_button_visual_state(
    mut login_btn_query: Query<
        (&Interaction, &mut ImageNode, &mut Transform),
        (With<LoginButton>, Without<RegisterButton>),
    >,
    mut register_btn_query: Query<
        (&Interaction, &mut ImageNode, &mut Transform),
        (With<RegisterButton>, Without<LoginButton>),
    >,
) {
    // Couleurs pour les états
    const NORMAL_COLOR: Color = Color::WHITE;
    const HOVER_COLOR: Color = Color::srgb(1.2, 1.2, 1.2); // Plus clair
    const PRESSED_COLOR: Color = Color::srgb(0.8, 0.8, 0.8); // Plus sombre

    // Scales pour les effets (utilise Transform pour ne pas affecter le layout)
    const SCALE_NORMAL: f32 = 1.0;
    const SCALE_HOVER: f32 = 1.05;
    const SCALE_PRESSED: f32 = 0.95;

    // Login button
    for (interaction, mut image, mut transform) in &mut login_btn_query {
        match *interaction {
            Interaction::Pressed => {
                image.color = PRESSED_COLOR;
                transform.scale = Vec3::splat(SCALE_PRESSED);
            }
            Interaction::Hovered => {
                image.color = HOVER_COLOR;
                transform.scale = Vec3::splat(SCALE_HOVER);
            }
            Interaction::None => {
                image.color = NORMAL_COLOR;
                transform.scale = Vec3::splat(SCALE_NORMAL);
            }
        }
    }

    // Register button
    for (interaction, mut image, mut transform) in &mut register_btn_query {
        match *interaction {
            Interaction::Pressed => {
                image.color = PRESSED_COLOR;
                transform.scale = Vec3::splat(SCALE_PRESSED);
            }
            Interaction::Hovered => {
                image.color = HOVER_COLOR;
                transform.scale = Vec3::splat(SCALE_HOVER);
            }
            Interaction::None => {
                image.color = NORMAL_COLOR;
                transform.scale = Vec3::splat(SCALE_NORMAL);
            }
        }
    }
}

// ===================================
// TEXT INPUT
// ===================================

/// Système pour gérer la touche Entrée pour déclencher la connexion
fn handle_enter_key(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut login_state: ResMut<LoginState>,
    auth_channel: Res<AuthChannel>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<StatusMessage>>,
    mut container_query: Query<(&mut BackgroundColor, &mut Visibility), (With<StatusMessageContainer>, Without<RegisterPopup>)>,
) {
    // Ne pas traiter si la popup d'inscription est ouverte
    if login_state.register_popup_open {
        return;
    }

    if !keyboard.just_pressed(KeyCode::Enter) && !keyboard.just_pressed(KeyCode::NumpadEnter) {
        return;
    }

    // Couleurs de fond pour les messages
    const ERROR_BG: Color = Color::srgba(0.6, 0.1, 0.1, 0.95);
    const INFO_BG: Color = Color::srgba(0.1, 0.2, 0.5, 0.95);
    const MESSAGE_DURATION: f32 = 4.0;

    if login_state.is_loading {
        return;
    }

    if login_state.username.is_empty() || login_state.password.is_empty() {
        if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
            **text = "Identifiants requis".to_string();
            *text_color = TextColor(Color::WHITE);
        }
        if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
            *bg = BackgroundColor(ERROR_BG);
            *vis = Visibility::Visible;
        }
        login_state.message_timer = Some(MESSAGE_DURATION);
        return;
    }
    if login_state.username.chars().count() < 3 {
        if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
            **text = "Username trop court (min 3 caracteres)".to_string();
            *text_color = TextColor(Color::WHITE);
        }
        if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
            *bg = BackgroundColor(ERROR_BG);
            *vis = Visibility::Visible;
        }
        login_state.message_timer = Some(MESSAGE_DURATION);
        return;
    }
    if login_state.password.chars().count() < 6 {
        if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
            **text = "Mot de passe trop court (min 6 caracteres)".to_string();
            *text_color = TextColor(Color::WHITE);
        }
        if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
            *bg = BackgroundColor(ERROR_BG);
            *vis = Visibility::Visible;
        }
        login_state.message_timer = Some(MESSAGE_DURATION);
        return;
    }

    login_state.is_loading = true;
    login_state.message_timer = None;

    if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
        **text = "Connexion en cours...".to_string();
        *text_color = TextColor(Color::WHITE);
    }
    if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
        *bg = BackgroundColor(INFO_BG);
        *vis = Visibility::Visible;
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

fn handle_text_input(
    mut key_events: EventReader<KeyboardInput>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut login_state: ResMut<LoginState>,
    mut text_query: Query<(&mut Text, &mut TextColor, &InputText)>,
    mut last_input_time: Local<f32>,
    mut repeat_delay: Local<f32>,
) {
    // Ne pas traiter si la popup d'inscription est ouverte
    if login_state.register_popup_open {
        return;
    }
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

    // Curseur clignotant (visible toutes les 0.5 secondes)
    let show_cursor = (time.elapsed_secs() * 2.0) as i32 % 2 == 0;
    let cursor = if show_cursor { "|" } else { " " };

    for (mut text, mut color, input_type) in &mut text_query {
        match input_type {
            InputText::Username => {
                let is_focused = login_state.focused_field == FocusedField::Username;
                if login_state.username.is_empty() {
                    if is_focused {
                        **text = format!("{}", cursor);
                        *color = TextColor(TEXT_WHITE);
                    } else {
                        **text = PH_USER.to_string();
                        *color = TextColor(TEXT_PLACEHOLDER);
                    }
                } else {
                    if is_focused {
                        **text = format!("{}{}", login_state.username, cursor);
                    } else {
                        **text = login_state.username.clone();
                    }
                    *color = TextColor(TEXT_WHITE);
                }
            }
            InputText::Password => {
                let is_focused = login_state.focused_field == FocusedField::Password;
                if login_state.password.is_empty() {
                    if is_focused {
                        **text = format!("{}", cursor);
                        *color = TextColor(TEXT_WHITE);
                    } else {
                        **text = PH_PASS.to_string();
                        *color = TextColor(TEXT_PLACEHOLDER);
                    }
                } else {
                    let char_count = login_state.password.chars().count();
                    let masked = "*".repeat(char_count);
                    if is_focused {
                        **text = format!("{}{}", masked, cursor);
                    } else {
                        **text = masked;
                    }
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
    mut container_query: Query<(&mut BackgroundColor, &mut Visibility), (With<StatusMessageContainer>, Without<RegisterPopup>)>,
) {
    // Ne pas traiter si la popup d'inscription est ouverte
    if login_state.register_popup_open {
        return;
    }
    
    // Couleurs de fond pour les messages (plus opaques)
    const ERROR_BG: Color = Color::srgba(0.6, 0.1, 0.1, 0.95);
    const INFO_BG: Color = Color::srgba(0.1, 0.2, 0.5, 0.95);
    const MESSAGE_DURATION: f32 = 4.0; // Durée d'affichage en secondes

    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            if login_state.is_loading {
                return;
            }

            if login_state.username.is_empty() || login_state.password.is_empty() {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Identifiants requis".to_string();
                    *text_color = TextColor(Color::WHITE);
                }
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(ERROR_BG);
                    *vis = Visibility::Visible;
                }
                login_state.message_timer = Some(MESSAGE_DURATION);
                return;
            }
            if login_state.username.chars().count() < 3 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Username trop court (min 3 caracteres)".to_string();
                    *text_color = TextColor(Color::WHITE);
                }
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(ERROR_BG);
                    *vis = Visibility::Visible;
                }
                login_state.message_timer = Some(MESSAGE_DURATION);
                return;
            }
            if login_state.password.chars().count() < 6 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Mot de passe trop court (min 6 caracteres)".to_string();
                    *text_color = TextColor(Color::WHITE);
                }
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(ERROR_BG);
                    *vis = Visibility::Visible;
                }
                login_state.message_timer = Some(MESSAGE_DURATION);
                return;
            }

            login_state.is_loading = true;
            login_state.message_timer = None; // Pas de timer pour le message de chargement

            if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                **text = "Connexion en cours...".to_string();
                *text_color = TextColor(Color::WHITE);
            }
            if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                *bg = BackgroundColor(INFO_BG);
                *vis = Visibility::Visible;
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
    mut popup_query: Query<&mut Visibility, With<RegisterPopup>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            // Ouvrir la popup d'inscription
            login_state.register_popup_open = true;
            login_state.register_username.clear();
            login_state.register_password.clear();
            login_state.register_focused_field = RegisterFocusedField::Username;
            
            for mut visibility in &mut popup_query {
                *visibility = Visibility::Visible;
            }
        }
    }
}

/// Ouvre la popup d'inscription
fn handle_register_popup_open(
    login_state: ResMut<LoginState>,
    mut popup_query: Query<&mut Visibility, With<RegisterPopup>>,
) {
    if login_state.register_popup_open {
        for mut visibility in &mut popup_query {
            if *visibility == Visibility::Hidden {
                *visibility = Visibility::Visible;
            }
        }
    }
}

/// Ferme la popup d'inscription
fn handle_register_popup_close(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<RegisterPopupCloseButton>)>,
    mut login_state: ResMut<LoginState>,
    mut popup_query: Query<&mut Visibility, With<RegisterPopup>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            login_state.register_popup_open = false;
            for mut visibility in &mut popup_query {
                *visibility = Visibility::Hidden;
            }
        }
    }
}

/// Gère le clic sur un champ de la popup d'inscription
fn handle_register_input_click(
    mut interaction_query: Query<(&Interaction, &RegisterInputField), Changed<Interaction>>,
    mut login_state: ResMut<LoginState>,
) {
    for (interaction, field) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            login_state.register_focused_field = RegisterFocusedField::from_input_field(*field);
        }
    }
}

/// Met à jour l'état visuel des champs de la popup
fn update_register_input_visual_state(
    mut input_query: Query<(&RegisterInputField, &mut BackgroundColor)>,
    login_state: Res<LoginState>,
) {
    if !login_state.register_popup_open {
        return;
    }
    
    for (field, mut bg) in &mut input_query {
        let focused = *field == login_state.register_focused_field.to_input_field();
        if focused {
            *bg = BackgroundColor(INPUT_BORDER_FOCUS);
        } else {
            *bg = BackgroundColor(INPUT_BORDER);
        }
    }
}

/// Gère la saisie de texte dans la popup d'inscription
fn handle_register_text_input(
    mut key_events: EventReader<KeyboardInput>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut login_state: ResMut<LoginState>,
    mut text_query: Query<(&mut Text, &mut TextColor, &RegisterInputText)>,
    mut last_input_time: Local<f32>,
    mut repeat_delay: Local<f32>,
) {
    if !login_state.register_popup_open {
        return;
    }

    const INITIAL_DELAY: f32 = 0.5;
    const REPEAT_RATE: f32 = 0.05;

    if keyboard.just_pressed(KeyCode::Tab) {
        login_state.register_focused_field = match login_state.register_focused_field {
            RegisterFocusedField::Username => RegisterFocusedField::Password,
            RegisterFocusedField::Password => RegisterFocusedField::Username,
        };
    }

    if keyboard.pressed(KeyCode::Backspace) {
        let current_time = time.elapsed_secs();

        if keyboard.just_pressed(KeyCode::Backspace) {
            *last_input_time = current_time;
            *repeat_delay = INITIAL_DELAY;
            match login_state.register_focused_field {
                RegisterFocusedField::Username => {
                    login_state.register_username.pop();
                }
                RegisterFocusedField::Password => {
                    login_state.register_password.pop();
                }
            }
        } else if current_time - *last_input_time > *repeat_delay {
            *last_input_time = current_time;
            *repeat_delay = REPEAT_RATE;
            match login_state.register_focused_field {
                RegisterFocusedField::Username => {
                    login_state.register_username.pop();
                }
                RegisterFocusedField::Password => {
                    login_state.register_password.pop();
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
                match login_state.register_focused_field {
                    RegisterFocusedField::Username => {
                        if login_state.register_username.chars().count() < 20 {
                            login_state.register_username.push(c);
                        }
                    }
                    RegisterFocusedField::Password => {
                        if login_state.register_password.chars().count() < 30 {
                            login_state.register_password.push(c);
                        }
                    }
                }
            }
        }
    }

    // Curseur clignotant
    let show_cursor = (time.elapsed_secs() * 2.0) as i32 % 2 == 0;
    let cursor = if show_cursor { "|" } else { " " };

    for (mut text, mut color, input_type) in &mut text_query {
        match input_type {
            RegisterInputText::Username => {
                let is_focused = login_state.register_focused_field == RegisterFocusedField::Username;
                if login_state.register_username.is_empty() {
                    if is_focused {
                        **text = format!("{}", cursor);
                        *color = TextColor(TEXT_WHITE);
                    } else {
                        **text = PH_USER.to_string();
                        *color = TextColor(TEXT_PLACEHOLDER);
                    }
                } else {
                    if is_focused {
                        **text = format!("{}{}", login_state.register_username, cursor);
                    } else {
                        **text = login_state.register_username.clone();
                    }
                    *color = TextColor(TEXT_WHITE);
                }
            }
            RegisterInputText::Password => {
                let is_focused = login_state.register_focused_field == RegisterFocusedField::Password;
                if login_state.register_password.is_empty() {
                    if is_focused {
                        **text = format!("{}", cursor);
                        *color = TextColor(TEXT_WHITE);
                    } else {
                        **text = PH_PASS.to_string();
                        *color = TextColor(TEXT_PLACEHOLDER);
                    }
                } else {
                    let char_count = login_state.register_password.chars().count();
                    let masked = "*".repeat(char_count);
                    if is_focused {
                        **text = format!("{}{}", masked, cursor);
                    } else {
                        **text = masked;
                    }
                    *color = TextColor(TEXT_WHITE);
                }
            }
        }
    }
}

/// Confirme l'inscription depuis la popup
fn handle_register_popup_confirm(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<RegisterPopupConfirmButton>)>,
    mut login_state: ResMut<LoginState>,
    auth_channel: Res<AuthChannel>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<StatusMessage>>,
    mut container_query: Query<(&mut BackgroundColor, &mut Visibility), (With<StatusMessageContainer>, Without<RegisterPopup>)>,
    mut popup_query: Query<&mut Visibility, With<RegisterPopup>>,
) {
    const ERROR_BG: Color = Color::srgba(0.6, 0.1, 0.1, 0.95);
    const INFO_BG: Color = Color::srgba(0.1, 0.2, 0.5, 0.95);
    const MESSAGE_DURATION: f32 = 4.0;

    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            if login_state.is_loading {
                return;
            }

            if login_state.register_username.is_empty() || login_state.register_password.is_empty() {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Identifiants requis".to_string();
                    *text_color = TextColor(Color::WHITE);
                }
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(ERROR_BG);
                    *vis = Visibility::Visible;
                }
                login_state.message_timer = Some(MESSAGE_DURATION);
                return;
            }
            if login_state.register_username.chars().count() < 3 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Username trop court (min 3 caracteres)".to_string();
                    *text_color = TextColor(Color::WHITE);
                }
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(ERROR_BG);
                    *vis = Visibility::Visible;
                }
                login_state.message_timer = Some(MESSAGE_DURATION);
                return;
            }
            if login_state.register_password.chars().count() < 6 {
                if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                    **text = "Mot de passe trop court (min 6 caracteres)".to_string();
                    *text_color = TextColor(Color::WHITE);
                }
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(ERROR_BG);
                    *vis = Visibility::Visible;
                }
                login_state.message_timer = Some(MESSAGE_DURATION);
                return;
            }

            login_state.is_loading = true;
            login_state.message_timer = None;

            // Fermer la popup
            login_state.register_popup_open = false;
            for mut visibility in &mut popup_query {
                *visibility = Visibility::Hidden;
            }

            if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
                **text = "Creation du compte...".to_string();
                *text_color = TextColor(Color::WHITE);
            }
            if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                *bg = BackgroundColor(INFO_BG);
                *vis = Visibility::Visible;
            }

            let username = login_state.register_username.clone();
            let password = login_state.register_password.clone();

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
    mut container_query: Query<(&mut BackgroundColor, &mut Visibility), (With<StatusMessageContainer>, Without<RegisterPopup>)>,
    mut login_state: ResMut<LoginState>,
    mut logged_user: ResMut<LoggedUser>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    // Couleurs de fond pour les messages (plus opaques)
    const SUCCESS_BG: Color = Color::srgba(0.1, 0.5, 0.1, 0.95);
    const ERROR_BG: Color = Color::srgba(0.6, 0.1, 0.1, 0.95);
    const MESSAGE_DURATION: f32 = 4.0;

    for event in events.read() {
        login_state.is_loading = false;

        if let Ok((mut text, mut text_color)) = status_query.get_single_mut() {
            **text = event.message.clone();

            if event.success {
                *text_color = TextColor(Color::WHITE);
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(SUCCESS_BG);
                    *vis = Visibility::Visible;
                }

                if let Some(ref token) = event.token {
                    if let Err(e) = session::save_token(token) {
                        println!("⚠ Erreur sauvegarde token: {}", e);
                    }
                }

                // Utiliser le username de la popup si disponible, sinon celui du formulaire principal
                let username = if !login_state.register_username.is_empty() {
                    login_state.register_username.clone()
                } else {
                    login_state.username.clone()
                };
                logged_user.username = username;
                logged_user.avatar_path = event.icon_url.clone().unwrap_or_default();
                
                // Nettoyer tous les champs
                login_state.username.clear();
                login_state.password.clear();
                login_state.register_username.clear();
                login_state.register_password.clear();

                next_state.set(AppState::Home);
            } else {
                *text_color = TextColor(Color::WHITE);
                if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                    *bg = BackgroundColor(ERROR_BG);
                    *vis = Visibility::Visible;
                }
                login_state.message_timer = Some(MESSAGE_DURATION);
            }
        }
    }
}

/// Système pour effacer le message de statut après un certain temps
fn clear_status_message(
    time: Res<Time>,
    mut login_state: ResMut<LoginState>,
    mut status_query: Query<&mut Text, With<StatusMessage>>,
    mut container_query: Query<(&mut BackgroundColor, &mut Visibility), With<StatusMessageContainer>>,
) {
    if let Some(timer) = login_state.message_timer.as_mut() {
        *timer -= time.delta_secs();
        if *timer <= 0.0 {
            login_state.message_timer = None;
            if let Ok(mut text) = status_query.get_single_mut() {
                **text = "".to_string();
            }
            if let Ok((mut bg, mut vis)) = container_query.get_single_mut() {
                *bg = BackgroundColor(Color::NONE);
                *vis = Visibility::Hidden;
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
