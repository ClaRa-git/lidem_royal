use super::{AppState, LoggedUser};
use bevy::audio::{AudioSink, Volume};
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crate::client::{network, session};
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::collections::HashMap;
use rfd::AsyncFileDialog;
use std::sync::OnceLock;

const INPUT_BG: Color = Color::srgb(0.12, 0.14, 0.22);
const INPUT_BG_FOCUS: Color = Color::srgb(0.18, 0.22, 0.35);
const ACCENT_GOLD: Color = Color::srgb(0.95, 0.82, 0.45);
const INPUT_BORDER_FOCUS: Color = Color::srgb(0.4, 0.6, 1.0);
const INPUT_BORDER_NORMAL: Color = Color::srgb(0.25, 0.28, 0.35);

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsState>()
            .init_resource::<AudioSettings>()
            .init_resource::<PasswordChannel>()
            .init_resource::<UsernameChannel>()
            .init_resource::<AvatarPickChannel>()
            .init_resource::<AvatarPresetListChannel>()
            .init_resource::<AvatarPresetApplyChannel>()
            .init_resource::<AvatarPresetThumbChannel>()
            .init_resource::<AvatarRemoteLoadChannel>()
            .init_resource::<AvatarUploadChannel>()
            .init_resource::<AudioSettingsChannel>()
            .init_resource::<CursorBlinkTimer>()
            .add_event::<PasswordResultEvent>()
            .add_event::<UsernameResultEvent>()
            .add_event::<AvatarPickResultEvent>()
            .add_event::<AvatarPresetListEvent>()
            .add_event::<AvatarPresetApplyEvent>()
            .add_event::<AvatarPresetThumbEvent>()
            .add_event::<AvatarRemoteLoadEvent>()
            .add_event::<AvatarUploadResultEvent>()
            .add_event::<AudioSettingsResultEvent>()
            .add_systems(OnEnter(AppState::Settings), setup_settings_ui)
            .add_systems(
                Update,
                (
                    handle_back_button,
                    handle_save_button,
                    handle_input_click,
                    handle_text_input,
                    update_input_visual_state,
                    update_cursor_blink,
                    handle_volume_buttons,
                    update_settings_music_volume,
                    handle_avatar_pick_button,
                    handle_preset_avatar_button,
                    handle_open_preset_popup,
                    handle_close_preset_popup,
                    update_settings_ui,
                    handle_logout_button,

                )
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(
                Update,
                (
                    poll_password_results,
                    handle_password_result,
                    poll_username_results,
                    handle_username_result,
                    poll_avatar_pick_results,
                    handle_avatar_pick_result,
                    poll_avatar_preset_list_results,
                    handle_avatar_preset_list_result,
                    poll_avatar_preset_apply_results,
                    handle_avatar_preset_apply_result,
                )
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(
                Update,
                (
                    poll_avatar_preset_thumb_results,
                    handle_avatar_preset_thumb_result,
                    poll_avatar_remote_load_results,
                    handle_avatar_remote_load_result,
                    poll_avatar_upload_results,
                    handle_avatar_upload_result,
                    poll_audio_settings_results,
                    handle_audio_settings_result,
                )
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(OnExit(AppState::Settings), cleanup_settings_ui);
    }
}

/// Runtime Tokio global partagé pour les requêtes HTTP
static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

/// Retourne un runtime Tokio partagé pour les tâches réseau.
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

#[derive(Component)]
struct SettingsScreen;

#[derive(Component)]
struct SettingsMusic;

#[derive(Component)]
struct LogoutButton;

type LogoutButtonQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Interaction, &'static mut BackgroundColor),
    (Changed<Interaction>, With<LogoutButton>),
>;

fn handle_logout_button(
    mut interaction_query: LogoutButtonQuery,
    mut next_state: ResMut<NextState<AppState>>,
    mut logged_user: ResMut<LoggedUser>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                let _ = session::delete_token();
                logged_user.username.clear();
                next_state.set(AppState::Login);
            }
            Interaction::Hovered => *color = BackgroundColor(Color::srgb(0.9, 0.3, 0.3)),
            Interaction::None => *color = BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
        }
    }
}

#[derive(Component)]
struct BackButton;

#[derive(Component)]
struct SaveButton;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum InputField {
    Username,
    Password,
}

#[derive(Component)]
enum InputText {
    Username,
    Password,
}

/// Curseur clignotant associé à un champ de saisie
#[derive(Component)]
struct InputCursor(InputField);

#[derive(Component)]
struct VolumeBarFill(AudioChannel);

#[derive(Component)]
struct VolumeValueText(AudioChannel);

#[derive(Component)]
struct VolumeDownButton(AudioChannel);

#[derive(Component)]
struct VolumeUpButton(AudioChannel);

#[derive(Clone, Copy)]
enum AudioChannel {
    Music,
    Sfx,
}

#[derive(Component)]
struct AvatarPreview;

#[derive(Component)]
struct AvatarPickButton;

#[derive(Component, Clone)]
struct PresetAvatarButton {
    filename: String,
}

#[derive(Component, Clone)]
struct PresetAvatarImage {
    filename: String,
}

#[derive(Component)]
struct PresetOpenButton;

#[derive(Component)]
struct PresetCloseButton;

#[derive(Component)]
struct PresetPopup;

#[derive(Component)]
struct PresetListContainer;

#[derive(Component)]
struct SettingsStatusMessage;

#[derive(Event, Clone)]
struct PasswordResultEvent {
    success: bool,
    message: String,
}

#[derive(Event, Clone)]
struct UsernameResultEvent {
    success: bool,
    message: String,
}

#[derive(Event, Clone)]
struct AvatarPickResultEvent {
    path: Option<String>,
    bytes: Option<Vec<u8>>,
    error: Option<String>,
}

#[derive(Event, Clone)]
struct AvatarPresetListEvent {
    presets: Vec<String>,
    error: Option<String>,
}

#[derive(Event, Clone)]
struct AvatarPresetApplyEvent {
    success: bool,
    message: String,
    icon_url: Option<String>,
    image_bytes: Option<Vec<u8>>,
}

#[derive(Event, Clone)]
struct AvatarPresetThumbEvent {
    filename: String,
    bytes: Option<Vec<u8>>,
    error: Option<String>,
}

#[derive(Event, Clone)]
struct AvatarRemoteLoadEvent {
    bytes: Option<Vec<u8>>,
    error: Option<String>,
    icon_url: Option<String>,
}

#[derive(Event, Clone)]
struct AvatarUploadResultEvent {
    success: bool,
    message: String,
    icon_url: Option<String>,
    image_bytes: Option<Vec<u8>>,
}

#[derive(Event, Clone)]
struct AudioSettingsResultEvent {
    success: bool,
    message: String,
    music_volume: Option<f32>,
    sfx_volume: Option<f32>,
}

#[derive(Resource)]
struct PasswordChannel {
    sender: Sender<PasswordResultEvent>,
    receiver: Receiver<PasswordResultEvent>,
}

impl Default for PasswordChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Resource)]
struct UsernameChannel {
    sender: Sender<UsernameResultEvent>,
    receiver: Receiver<UsernameResultEvent>,
}

impl Default for UsernameChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

/// Timer pour le clignotement du curseur
#[derive(Resource)]
struct CursorBlinkTimer {
    timer: Timer,
    visible: bool,
}

impl Default for CursorBlinkTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.5, TimerMode::Repeating),
            visible: true,
        }
    }
}

#[derive(Resource)]
struct AvatarPickChannel {
    sender: Sender<AvatarPickResultEvent>,
    receiver: Receiver<AvatarPickResultEvent>,
}

impl Default for AvatarPickChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Resource)]
struct AvatarPresetListChannel {
    sender: Sender<AvatarPresetListEvent>,
    receiver: Receiver<AvatarPresetListEvent>,
}

impl Default for AvatarPresetListChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}



#[derive(Resource)]
struct AvatarPresetApplyChannel {
    sender: Sender<AvatarPresetApplyEvent>,
    receiver: Receiver<AvatarPresetApplyEvent>,
}

impl Default for AvatarPresetApplyChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Resource)]
struct AvatarPresetThumbChannel {
    sender: Sender<AvatarPresetThumbEvent>,
    receiver: Receiver<AvatarPresetThumbEvent>,
}

impl Default for AvatarPresetThumbChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Resource)]
struct AvatarUploadChannel {
    sender: Sender<AvatarUploadResultEvent>,
    receiver: Receiver<AvatarUploadResultEvent>,
}

impl Default for AvatarUploadChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Resource)]
struct AvatarRemoteLoadChannel {
    sender: Sender<AvatarRemoteLoadEvent>,
    receiver: Receiver<AvatarRemoteLoadEvent>,
}

impl Default for AvatarRemoteLoadChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Resource)]
struct AudioSettingsChannel {
    sender: Sender<AudioSettingsResultEvent>,
    receiver: Receiver<AudioSettingsResultEvent>,
}

impl Default for AudioSettingsChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

#[derive(Resource)]
struct SettingsState {
    username_input: String,
    avatar_path_input: String,
    password_input: String,
    avatar_handle: Option<Handle<Image>>,
    placeholder_handle: Option<Handle<Image>>,
    focused_field: Option<InputField>,
    music_volume: f32,
    sfx_volume: f32,
    avatar_pick_in_flight: bool,
    avatar_remote_in_flight: bool,
    avatar_presets: Vec<String>,
    avatar_preset_thumbs: HashMap<String, Handle<Image>>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            username_input: String::new(),
            avatar_path_input: String::new(),
            password_input: String::new(),
            avatar_handle: None,
            placeholder_handle: None,
            focused_field: None,
            music_volume: 0.5,
            sfx_volume: 0.5,
            avatar_pick_in_flight: false,
            avatar_remote_in_flight: false,
            avatar_presets: Vec::new(),
            avatar_preset_thumbs: HashMap::new(),
        }
    }
}

#[derive(Resource)]
pub(crate) struct AudioSettings {
    pub(crate) music_volume: f32,
    pub(crate) sfx_volume: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music_volume: 0.5,
            sfx_volume: 0.5,
        }
    }
}

/// Construit l’interface des paramètres et initialise l’état local.
fn setup_settings_ui(
    mut commands: Commands,
    mut settings_state: ResMut<SettingsState>,
    logged_user: Res<LoggedUser>,
    audio_settings: Res<AudioSettings>,
    mut images: ResMut<Assets<Image>>,
    avatar_preset_list_channel: Res<AvatarPresetListChannel>,
    avatar_remote_load_channel: Res<AvatarRemoteLoadChannel>,
    asset_server: Res<AssetServer>,
    audio_settings_channel: Res<AudioSettingsChannel>,
) {
    let font = asset_server.load("fonts/Bungee-Regular.ttf");
    println!("[SETTINGS] LoggedUser.avatar_path actuel: '{}'", logged_user.avatar_path);
    settings_state.username_input = logged_user.username.clone();
    settings_state.avatar_path_input = logged_user.avatar_path.clone();
    settings_state.password_input.clear();
    settings_state.focused_field = Some(InputField::Username);
    settings_state.music_volume = audio_settings.music_volume;
    settings_state.sfx_volume = audio_settings.sfx_volume;
    settings_state.avatar_handle = None;
    settings_state.avatar_remote_in_flight = false;
    
    // Charger les paramètres audio depuis le serveur
    if let Some(token) = session::load_token() {
        let sender = audio_settings_channel.sender.clone();
        let rt = get_runtime();
        rt.spawn(async move {
            let result = match network::get_audio_settings(token).await {
                Ok(response) => AudioSettingsResultEvent {
                    success: response.success,
                    message: String::new(),
                    music_volume: Some(response.music_volume),
                    sfx_volume: Some(response.sfx_volume),
                },
                Err(e) => AudioSettingsResultEvent {
                    success: false,
                    message: e,
                    music_volume: None,
                    sfx_volume: None,
                },
            };
            sender.send(result).ok();
        });
    }
    
    let avatar_path = settings_state.avatar_path_input.trim().to_string();
    println!("[SETTINGS] Avatar path pour chargement: '{}'", avatar_path);
    let placeholder = ensure_placeholder_avatar(&mut settings_state, &mut images);

    if is_remote_avatar_path(&avatar_path) {
        println!("[SETTINGS] Chargement avatar distant...");
        settings_state.avatar_handle = Some(placeholder.clone());
        settings_state.avatar_remote_in_flight = true;
        request_remote_avatar(&avatar_remote_load_channel, avatar_path);
    } else if avatar_path.is_empty() {
        println!("[SETTINGS] Avatar path vide, récupération depuis session...");
        if let Some(token) = session::load_token() {
            settings_state.avatar_handle = Some(placeholder.clone());
            settings_state.avatar_remote_in_flight = true;
            request_remote_avatar_from_session(&avatar_remote_load_channel, token);
        } else {
            settings_state.avatar_handle = Some(placeholder.clone());
        }
    } else {
        let handle = load_avatar_from_path(&settings_state.avatar_path_input, &mut images)
            .ok()
            .unwrap_or_else(|| placeholder.clone());
        set_settings_avatar_handle(&mut settings_state, &mut images, handle);
    }

    commands.spawn((Camera2d, SettingsScreen));

    let music_handle = asset_server.load("sounds/music_intro.mp3");
    commands.spawn((
        AudioPlayer::new(music_handle),
        PlaybackSettings {
            volume: Volume::new(settings_state.music_volume),
            ..PlaybackSettings::LOOP
        },
        SettingsMusic,
        SettingsScreen,
    ));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.05, 0.05, 0.1)),
            SettingsScreen,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Paramètres"),
                TextFont {
                    font: font.clone(),
                    font_size: 48.0,
                    ..default()
                },
                TextColor(ACCENT_GOLD),
                Node {
                    margin: UiRect::top(Val::Px(32.0)),
                    ..default()
                },
            ));

            parent.spawn((
                Text::new("Profil"),
                TextFont {
                    font: font.clone(),
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::top(Val::Px(24.0)),
                    ..default()
                },
            ));

            spawn_input_row(
                parent,
                &font,
                "Pseudo",
                InputField::Username,
                InputText::Username,
            );

            parent.spawn((
                Text::new("Avatar"),
                TextFont {
                    font: font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.9, 0.95)),
                Node {
                    margin: UiRect::top(Val::Px(12.0)),
                    ..default()
                },
            ));

            spawn_avatar_picker(parent, &font, settings_state.avatar_handle.clone());

            spawn_input_row(
                parent,
                &font,
                "Modifier le mot de passe",
                InputField::Password,
                InputText::Password,
            );

            parent.spawn((
                Text::new("Audio"),
                TextFont {
                    font: font.clone(),
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::top(Val::Px(24.0)),
                    ..default()
                },
            ));

            spawn_volume_controls(parent, &font, "Musique", AudioChannel::Music);
            spawn_volume_controls(parent, &font, "Effets", AudioChannel::Sfx);

            parent
                .spawn((
                    Button,
                    Node {
                        margin: UiRect::top(Val::Px(24.0)),
                        padding: UiRect::all(Val::Px(12.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
                    SettingsScreen,
                    SaveButton,
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("Enregistrer"),
                        TextFont {
                            font: font.clone(),
                            font_size: 18.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            parent
                .spawn((
                    Button,
                    Node {
                        margin: UiRect::top(Val::Px(12.0)),
                        padding: UiRect::all(Val::Px(12.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
                    SettingsScreen,
                    BackButton,
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("Retour"),
                        TextFont {
                            font: font.clone(),
                            font_size: 18.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                parent
                        .spawn((
                            Button,
                            Node {
                                margin: UiRect::top(Val::Px(12.0)),
                                padding: UiRect::all(Val::Px(12.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.8, 0.2, 0.2)),
                            SettingsScreen,
                            LogoutButton,
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Text::new("Déconnexion"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
            parent.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.3, 1.0, 0.3)),
                Node {
                    margin: UiRect::top(Val::Px(10.0)),
                    ..default()
                },
                SettingsStatusMessage,
            ));
        });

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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            ZIndex(10),
            Visibility::Hidden,
            SettingsScreen,
            PresetPopup,
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Percent(70.0),
                        height: Val::Percent(60.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        padding: UiRect::all(Val::Px(16.0)),
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.08, 0.09, 0.14)),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|panel| {
                    panel
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(32.0),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .with_children(|header| {
                            header.spawn((
                                Text::new("Choisir un avatar"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));

                            header
                                .spawn((
                                    Button,
                                    Node {
                                        padding: UiRect::horizontal(Val::Px(10.0)),
                                        height: Val::Px(28.0),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.25, 0.65, 1.0)),
                                    PresetCloseButton,
                                ))
                                .with_children(|button| {
                                    button.spawn((
                                        Text::new("Fermer"),
                                        TextFont {
                                            font: font.clone(),
                                            font_size: 12.0,
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                        });

                    panel.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(80.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            align_items: AlignItems::FlexStart,
                            justify_content: JustifyContent::FlexStart,
                            // Aligne les lignes en haut pour éviter les gros espaces sur mobile.
                            align_content: AlignContent::FlexStart,
                            // Espacement réduit pour afficher plus d'avatars par page.
                            row_gap: Val::Px(3.0),
                            column_gap: Val::Px(6.0),
                            ..default()
                        },
                        PresetListContainer,
                    ));

                    panel
                        .spawn((
                            Button,
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(40.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                margin: UiRect::top(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
                            AvatarPickButton,
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Text::new("Choisir depuis un fichier..."),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                });
        });

    request_avatar_presets(&avatar_preset_list_channel);
}

/// Ajoute une ligne de saisie (label + champ interactif).
fn spawn_input_row(
    parent: &mut ChildBuilder,
    font: &Handle<Font>,
    label: &str,
    field: InputField,
    text_type: InputText,
) {
    parent.spawn((
        Text::new(label),
        TextFont {
            font: font.clone(),
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.85, 0.9, 0.95)),
        Node {
            margin: UiRect::top(Val::Px(12.0)),
            ..default()
        },
    ));

    parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(70.0),
                height: Val::Px(42.0),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::Px(12.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(INPUT_BG),
            BorderColor(INPUT_BORDER_NORMAL),
            BorderRadius::all(Val::Px(6.0)),
            SettingsScreen,
            field,
        ))
        .with_children(|input| {
            // Conteneur pour le texte et le curseur
            input.spawn((
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                // Node {
                //     flex_direction: FlexDirection::Row,
                //     align_items: AlignItems::Center,
                //     ..default()
                // }
            )).with_children(|row| {
                row.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    text_type,
                ));
                // Curseur clignotant
                row.spawn((
                    Text::new("|"),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    InputCursor(field),
                    Visibility::Hidden,
                ));
            });
        });
}

/// Lance une requête asynchrone pour récupérer les avatars prédéfinis.
fn request_avatar_presets(channel: &AvatarPresetListChannel) {
    let sender = channel.sender.clone();
    let rt = get_runtime();
    rt.spawn(async move {
        let result = match network::fetch_avatar_presets().await {
            Ok(response) => AvatarPresetListEvent {
                presets: response.presets,
                error: None,
            },
            Err(message) => AvatarPresetListEvent {
                presets: Vec::new(),
                error: Some(message),
            },
        };
        sender.send(result).ok();
    });
}

/// Indique si l’avatar est un URL distant.
fn is_remote_avatar_path(path: &str) -> bool {
    path.starts_with("http") || path.starts_with("/download_avatar")
}

/// Charge un avatar distant (URL) lors de l’ouverture des paramètres.
fn request_remote_avatar(channel: &AvatarRemoteLoadChannel, path: String) {
    let sender = channel.sender.clone();
    let rt = get_runtime();
    rt.spawn(async move {
        let icon_url = path.clone();
        let full_url = if path.starts_with("http") {
            path
        } else {
            format!("{}{}", network::server_url(), path)
        };

        let event = match network::fetch_image_bytes(full_url).await {
            Ok(bytes) => AvatarRemoteLoadEvent {
                bytes: Some(bytes),
                error: None,
                icon_url: Some(icon_url.clone()),
            },
            Err(message) => AvatarRemoteLoadEvent {
                bytes: None,
                error: Some(message),
                icon_url: Some(icon_url),
            },
        };

        sender.send(event).ok();
    });
}

/// Charge l’avatar associé à la session si aucun chemin local n’est connu.
fn request_remote_avatar_from_session(channel: &AvatarRemoteLoadChannel, token: String) {
    let sender = channel.sender.clone();
    let rt = get_runtime();
    rt.spawn(async move {
        let response = match network::verify_session(token).await {
            Ok(resp) if resp.success => resp,
            _ => {
                sender
                    .send(AvatarRemoteLoadEvent {
                        bytes: None,
                        error: Some("Session invalide".to_string()),
                        icon_url: None,
                    })
                    .ok();
                return;
            }
        };

        let Some(path) = response.icon_url else {
            sender
                .send(AvatarRemoteLoadEvent {
                    bytes: None,
                    error: Some("Avatar introuvable".to_string()),
                    icon_url: None,
                })
                .ok();
            return;
        };

        let full_url = if path.starts_with("http") {
            path.clone()
        } else {
            format!("{}{}", network::server_url(), path)
        };

        let event = match network::fetch_image_bytes(full_url).await {
            Ok(bytes) => AvatarRemoteLoadEvent {
                bytes: Some(bytes),
                error: None,
                icon_url: Some(path),
            },
            Err(message) => AvatarRemoteLoadEvent {
                bytes: None,
                error: Some(message),
                icon_url: Some(path),
            },
        };

        sender.send(event).ok();
    });
}

/// Affiche l’avatar actuel et le bouton de sélection locale.
fn spawn_avatar_picker(parent: &mut ChildBuilder, font: &Handle<Font>, avatar_handle: Option<Handle<Image>>) {
    parent
        .spawn((
            Node {
                width: Val::Percent(70.0),
                height: Val::Px(110.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                margin: UiRect::top(Val::Px(10.0)),
                ..default()
            },
            SettingsScreen,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: Val::Px(96.0),
                    height: Val::Px(96.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BorderRadius::all(Val::Px(48.0)),
                BackgroundColor(Color::srgb(0.2, 0.2, 0.25)),
                ImageNode::new(
                    avatar_handle.unwrap_or_else(|| Handle::<Image>::default()),
                ),
                AvatarPreview,
            ));

            row
                .spawn((
                    Button,
                    Node {
                        padding: UiRect::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
                    PresetOpenButton,
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("Choisir..."),
                        TextFont {
                            font: font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

/// Ajoute les contrôles de volume (boutons + barre + texte).
fn spawn_volume_controls(parent: &mut ChildBuilder, font: &Handle<Font>, label: &str, channel: AudioChannel) {
    parent.spawn((
        Text::new(label),
        TextFont {
            font: font.clone(),
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.85, 0.9, 0.95)),
        Node {
            margin: UiRect::top(Val::Px(12.0)),
            ..default()
        },
    ));

    parent
        .spawn((
            Node {
                width: Val::Percent(70.0),
                height: Val::Px(42.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                margin: UiRect::top(Val::Px(6.0)),
                ..default()
            },
            SettingsScreen,
        ))
        .with_children(|row| {
            row
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(40.0),
                        height: Val::Px(32.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.3, 0.3, 0.4)),
                    VolumeDownButton(channel),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("-"),
                        TextFont {
                            font: font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            row.spawn((
                Node {
                    width: Val::Percent(70.0),
                    height: Val::Px(18.0),
                    position_type: PositionType::Relative,
                    overflow: Overflow::clip(),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.2)),
                BorderColor(ACCENT_GOLD),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        width: Val::Percent(0.0),
                        height: Val::Percent(100.0),
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.25, 0.65, 1.0)),
                    VolumeBarFill(channel),
                ));

                bar.spawn((
                    Text::new("0%"),
                    TextFont {
                        font: font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                    VolumeValueText(channel),
                ));
            });

            row
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(40.0),
                        height: Val::Px(32.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.3, 0.3, 0.4)),
                    VolumeUpButton(channel),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("+"),
                        TextFont {
                            font: font.clone(),
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

/// Gère le bouton de retour vers l’écran d’accueil.
fn handle_back_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<BackButton>)>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.5, 0.5, 0.5));
                next_state.set(AppState::Home);
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.3, 0.7, 1.0));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.2, 0.6, 0.9));
            }
        }
    }
}

/// Enregistre les réglages et déclenche le changement de mot de passe si demandé.
fn handle_save_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<SaveButton>)>,
    mut logged_user: ResMut<LoggedUser>,
    mut audio_settings: ResMut<AudioSettings>,
    settings_state: Res<SettingsState>,
    password_channel: Res<PasswordChannel>,
    username_channel: Res<UsernameChannel>,
    audio_settings_channel: Res<AudioSettingsChannel>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.5, 0.5, 0.5));
                
                // Mettre à jour les réglages audio localement
                audio_settings.music_volume = settings_state.music_volume;
                audio_settings.sfx_volume = settings_state.sfx_volume;
                
                // Sauvegarder les paramètres audio dans la BDD
                if let Some(token) = session::load_token() {
                    let sender = audio_settings_channel.sender.clone();
                    let music_vol = settings_state.music_volume;
                    let sfx_vol = settings_state.sfx_volume;
                    let rt = get_runtime();
                    rt.spawn(async move {
                        let result = match network::update_audio_settings(token, music_vol, sfx_vol).await {
                            Ok(response) => AudioSettingsResultEvent {
                                success: response.success,
                                message: response.message,
                                music_volume: None,
                                sfx_volume: None,
                            },
                            Err(e) => AudioSettingsResultEvent {
                                success: false,
                                message: e,
                                music_volume: None,
                                sfx_volume: None,
                            },
                        };
                        sender.send(result).ok();
                    });
                }

                // Mettre à jour le nom d'utilisateur si modifié
                let new_username = settings_state.username_input.trim().to_string();
                if !new_username.is_empty() && new_username != logged_user.username {
                    if let Some(token) = session::load_token() {
                        let sender = username_channel.sender.clone();
                        let rt = get_runtime();
                        rt.spawn(async move {
                            let result = match network::change_username(token, new_username).await {
                                Ok(response) => UsernameResultEvent {
                                    success: response.success,
                                    message: response.message,
                                },
                                Err(e) => UsernameResultEvent {
                                    success: false,
                                    message: e,
                                },
                            };
                            sender.send(result).ok();
                        });
                    }
                }

                // Mettre à jour le mot de passe si fourni
                let new_password = settings_state.password_input.trim().to_string();
                if !new_password.is_empty() {
                    if let Some(token) = session::load_token() {
                        let sender = password_channel.sender.clone();
                        let rt = get_runtime();
                        rt.spawn(async move {
                            let result = match network::change_password(token, new_password).await {
                                Ok(response) => PasswordResultEvent {
                                    success: response.success,
                                    message: response.message,
                                },
                                Err(e) => PasswordResultEvent {
                                    success: false,
                                    message: e,
                                },
                            };
                            sender.send(result).ok();
                        });
                    }
                }

                // Mettre à jour le chemin de l'avatar localement
                logged_user.avatar_path = settings_state.avatar_path_input.trim().to_string();
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.3, 0.7, 1.0));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.2, 0.6, 0.9));
            }
        }
    }
}

/// Positionne le focus sur le champ cliqué.
fn handle_input_click(
    mut interaction_query: Query<(&Interaction, &InputField), Changed<Interaction>>,
    mut settings_state: ResMut<SettingsState>,
) {
    for (interaction, field) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            // Si on clique sur le champ mot de passe, le vider
            if *field == InputField::Password {
                settings_state.password_input.clear();
            }
            settings_state.focused_field = Some(*field);
        }
    }
}

/// Capture la saisie clavier pour le champ actif.
fn handle_text_input(
    mut key_events: EventReader<KeyboardInput>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut settings_state: ResMut<SettingsState>,
) {
    if keyboard.just_pressed(KeyCode::Tab) {
        settings_state.focused_field = match settings_state.focused_field {
            Some(InputField::Username) => Some(InputField::Password),
            Some(InputField::Password) => Some(InputField::Username),
            None => Some(InputField::Username),
        };
    }

    if keyboard.just_pressed(KeyCode::Backspace) {
        match settings_state.focused_field {
            Some(InputField::Username) => {
                settings_state.username_input.pop();
            }
            Some(InputField::Password) => {
                settings_state.password_input.pop();
            }
            None => {}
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
                match settings_state.focused_field {
                    Some(InputField::Username) => {
                        if settings_state.username_input.chars().count() < 20 {
                            settings_state.username_input.push(c);
                        }
                    }
                    Some(InputField::Password) => {
                        if settings_state.password_input.chars().count() < 64 {
                            settings_state.password_input.push(c);
                        }
                    }
                    None => {}
                }
            }
        }
    }
}

/// Met à jour le style visuel des champs selon le focus.
fn update_input_visual_state(
    mut input_query: Query<(&InputField, &mut BackgroundColor, &mut BorderColor)>,
    settings_state: Res<SettingsState>,
) {
    for (field, mut color, mut border) in &mut input_query {
        if Some(*field) == settings_state.focused_field {
            *color = BackgroundColor(INPUT_BG_FOCUS);
            *border = BorderColor(INPUT_BORDER_FOCUS);
        } else {
            *color = BackgroundColor(INPUT_BG);
            *border = BorderColor(INPUT_BORDER_NORMAL);
        }
    }
}

/// Met à jour le clignotement du curseur dans les champs de saisie.
fn update_cursor_blink(
    time: Res<Time>,
    mut cursor_timer: ResMut<CursorBlinkTimer>,
    settings_state: Res<SettingsState>,
    mut cursor_query: Query<(&InputCursor, &mut Visibility)>,
) {
    cursor_timer.timer.tick(time.delta());
    
    if cursor_timer.timer.just_finished() {
        cursor_timer.visible = !cursor_timer.visible;
    }

    for (cursor, mut visibility) in &mut cursor_query {
        if Some(cursor.0) == settings_state.focused_field && cursor_timer.visible {
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Ajuste les volumes musique/SFX via les boutons +/–.
fn handle_volume_buttons(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut down_query: Query<(&Interaction, &VolumeDownButton), Changed<Interaction>>,
    mut up_query: Query<(&Interaction, &VolumeUpButton), Changed<Interaction>>,
    mut settings_state: ResMut<SettingsState>,
) {
    for (interaction, button) in &mut down_query {
        if *interaction == Interaction::Pressed {
            let volume = volume_mut(&mut settings_state, button.0);
            *volume = (*volume - 0.05).clamp(0.0, 1.0);
            if matches!(button.0, AudioChannel::Sfx) {
                spawn_sfx_preview(&mut commands, &asset_server, *volume);
            }
        }
    }
    for (interaction, button) in &mut up_query {
        if *interaction == Interaction::Pressed {
            let volume = volume_mut(&mut settings_state, button.0);
            *volume = (*volume + 0.05).clamp(0.0, 1.0);
            if matches!(button.0, AudioChannel::Sfx) {
                spawn_sfx_preview(&mut commands, &asset_server, *volume);
            }
        }
    }
}

fn update_settings_music_volume(
    settings_state: Res<SettingsState>,
    music_query: Query<&AudioSink, With<SettingsMusic>>,
) {
    if !settings_state.is_changed() {
        return;
    }

    for sink in &music_query {
        sink.set_volume(settings_state.music_volume);
    }
}

fn spawn_sfx_preview(commands: &mut Commands, asset_server: &AssetServer, volume: f32) {
    if volume <= 0.0 {
        return;
    }

    let sfx_handle = asset_server.load("sounds/sfx28-attack-338386.mp3");
    commands.spawn((
        AudioPlayer::new(sfx_handle),
        PlaybackSettings {
            volume: Volume::new(volume),
            ..PlaybackSettings::DESPAWN
        },
        SettingsScreen,
    ));
}

/// Ouvre le sélecteur de fichier pour choisir un avatar local.
fn handle_avatar_pick_button(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<AvatarPickButton>)>,
    mut settings_state: ResMut<SettingsState>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
    avatar_pick_channel: Res<AvatarPickChannel>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            if settings_state.avatar_pick_in_flight {
                continue;
            }
            settings_state.avatar_pick_in_flight = true;
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = "Ouverture du sélecteur...".to_string();
                *color = TextColor(Color::srgb(0.9, 0.9, 0.9));
            }

            let sender = avatar_pick_channel.sender.clone();
            let rt = get_runtime();
            rt.spawn(async move {
                let result = AsyncFileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg"])
                    .pick_file()
                    .await;

                let event = match result {
                    Some(file) => {
                        let path = file.path().display().to_string();
                        // Read file bytes for upload
                        match tokio::fs::read(&path).await {
                            Ok(bytes) => AvatarPickResultEvent {
                                path: Some(path),
                                bytes: Some(bytes),
                                error: None,
                            },
                            Err(e) => AvatarPickResultEvent {
                                path: Some(path),
                                bytes: None,
                                error: Some(format!("Erreur lecture fichier: {}", e)),
                            },
                        }
                    },
                    None => AvatarPickResultEvent {
                        path: None,
                        bytes: None,
                        error: Some("Sélection annulée ou accès refusé".to_string()),
                    },
                };
                sender.send(event).ok();
            });
        }
    }
}

/// Transfère les résultats du sélecteur d’avatar dans les events Bevy.
fn poll_avatar_pick_results(
    avatar_pick_channel: Res<AvatarPickChannel>,
    mut events: EventWriter<AvatarPickResultEvent>,
) {
    while let Ok(result) = avatar_pick_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Applique l'avatar choisi localement et lance l'upload au serveur.
fn handle_avatar_pick_result(
    mut events: EventReader<AvatarPickResultEvent>,
    mut settings_state: ResMut<SettingsState>,
    mut images: ResMut<Assets<Image>>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
    mut popup_query: Query<&mut Visibility, With<PresetPopup>>,
    avatar_upload_channel: Res<AvatarUploadChannel>,
) {
    for event in events.read() {
        settings_state.avatar_pick_in_flight = false;

        if let Some(ref message) = event.error {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = message.clone();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
            continue;
        }

        let Some(ref path) = event.path else { continue };
        let Some(ref bytes) = event.bytes else {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = "Erreur: impossible de lire le fichier".to_string();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
            continue;
        };

        // Display local preview immediately
        match load_avatar_from_bytes(bytes, &mut images) {
            Ok(handle) => {
                set_settings_avatar_handle(&mut settings_state, &mut images, handle);
                if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                    **text = "Upload en cours...".to_string();
                    *color = TextColor(Color::srgb(0.9, 0.9, 0.9));
                }
                // Fermer la popup après sélection réussie
                for mut visibility in &mut popup_query {
                    *visibility = Visibility::Hidden;
                }
            }
            Err(message) => {
                if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                    **text = message;
                    *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
                }
                continue;
            }
        }

        // Upload to server
        let Some(token) = session::load_token() else {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = "Session introuvable".to_string();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
            continue;
        };

        let filename = std::path::Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("avatar.png")
            .to_string();

        let image_bytes = bytes.clone();
        let sender = avatar_upload_channel.sender.clone();
        settings_state.avatar_path_input = path.clone();
        let rt = get_runtime();
        rt.spawn(async move {
            let result = match network::upload_avatar(token, image_bytes.clone(), filename).await {
                Ok(response) => {
                    if response.success {
                        AvatarUploadResultEvent {
                            success: true,
                            message: response.message,
                            icon_url: response.icon_url,
                            image_bytes: Some(image_bytes),
                        }
                    } else {
                        AvatarUploadResultEvent {
                            success: false,
                            message: response.message,
                            icon_url: None,
                            image_bytes: None,
                        }
                    }
                }
                Err(message) => AvatarUploadResultEvent {
                    success: false,
                    message,
                    icon_url: None,
                    image_bytes: None,
                },
            };
            sender.send(result).ok();
        });
    }
}
/// Transfère la liste d’avatars prédéfinis dans les events Bevy.
fn poll_avatar_preset_list_results(
    avatar_preset_list_channel: Res<AvatarPresetListChannel>,
    mut events: EventWriter<AvatarPresetListEvent>,
) {
    while let Ok(result) = avatar_preset_list_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Remplit la popup avec les avatars prédéfinis reçus.
fn handle_avatar_preset_list_result(
    mut events: EventReader<AvatarPresetListEvent>,
    mut commands: Commands,
    mut settings_state: ResMut<SettingsState>,
    avatar_preset_thumb_channel: Res<AvatarPresetThumbChannel>,
    mut images: ResMut<Assets<Image>>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
    container_query: Query<(Entity, Option<&Children>), With<PresetListContainer>>,
    asset_server: Res<AssetServer>,
) {
    let font = asset_server.load("fonts/Bungee-Regular.ttf");
    for event in events.read() {
        if let Some(ref message) = event.error {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = message.clone();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
        }

        settings_state.avatar_presets = event.presets.clone();

        let Ok((container, children)) = container_query.get_single() else { continue };
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(*child).try_despawn_recursive();
            }
        }

        let placeholder = ensure_placeholder_avatar(&mut settings_state, &mut images);

        commands.entity(container).with_children(|parent| {
            if settings_state.avatar_presets.is_empty() {
                parent.spawn((
                    Text::new("Aucun avatar prédéfini"),
                    TextFont {
                        font: font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.8, 0.8, 0.8)),
                ));
            } else {
                for preset in &settings_state.avatar_presets {
                    let cached_thumb = settings_state.avatar_preset_thumbs.get(preset).cloned();
                    let thumb_handle = cached_thumb.unwrap_or_else(|| placeholder.clone());
                    parent
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(64.0),
                                height: Val::Px(64.0),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            // Même style rond que l’avatar principal.
                            BorderRadius::all(Val::Px(32.0)),
                            BackgroundColor(Color::srgb(0.2, 0.6, 0.9)),
                            // L’image est sur le bouton pour être découpée en rond.
                            ImageNode::new(thumb_handle),
                            PresetAvatarButton {
                                filename: preset.clone(),
                            },
                            // Marqueur pour retrouver l’image à mettre à jour.
                            PresetAvatarImage {
                                filename: preset.clone(),
                            },
                        ))
                        ;

                    let filename = preset.clone();
                    let sender = avatar_preset_thumb_channel.sender.clone();
                    let rt = get_runtime();
                    rt.spawn(async move {
                        let url = format!("{}/download_avatar/{}", network::server_url(), filename);
                        let event = match network::fetch_image_bytes(url).await {
                            Ok(bytes) => AvatarPresetThumbEvent {
                                filename,
                                bytes: Some(bytes),
                                error: None,
                            },
                            Err(message) => AvatarPresetThumbEvent {
                                filename,
                                bytes: None,
                                error: Some(message),
                            },
                        };
                        sender.send(event).ok();
                    });
                }
            }
        });
    }
}

/// Applique un avatar prédéfini côté serveur puis télécharge l’image.
fn handle_preset_avatar_button(
    mut interaction_query: Query<(&Interaction, &PresetAvatarButton), Changed<Interaction>>,
    avatar_preset_apply_channel: Res<AvatarPresetApplyChannel>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
) {
    for (interaction, button) in &mut interaction_query {
        if *interaction != Interaction::Pressed {
            continue;
        }

        let Some(token) = session::load_token() else {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = "Session introuvable".to_string();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
            continue;
        };

        if let Ok((mut text, mut color)) = status_query.get_single_mut() {
            **text = "Application de l'avatar...".to_string();
            *color = TextColor(Color::srgb(0.9, 0.9, 0.9));
        }

        let filename = button.filename.clone();
        let sender = avatar_preset_apply_channel.sender.clone();
        let rt = get_runtime();
        rt.spawn(async move {
            let result = match network::set_avatar_preset(token, filename).await {
                Ok(response) => {
                    if response.success {
                        let icon_url = response.icon_url.unwrap_or_default();
                        let full_url = if icon_url.starts_with("http") {
                            icon_url.clone()
                        } else {
                            format!("{}{}", network::server_url(), icon_url)
                        };
                        match network::fetch_image_bytes(full_url).await {
                            Ok(bytes) => AvatarPresetApplyEvent {
                                success: true,
                                message: response.message,
                                icon_url: if icon_url.is_empty() { None } else { Some(icon_url) },
                                image_bytes: Some(bytes),
                            },
                            Err(message) => AvatarPresetApplyEvent {
                                success: false,
                                message,
                                icon_url: None,
                                image_bytes: None,
                            },
                        }
                    } else {
                        AvatarPresetApplyEvent {
                            success: false,
                            message: response.message,
                            icon_url: None,
                            image_bytes: None,
                        }
                    }
                }
                Err(message) => AvatarPresetApplyEvent {
                    success: false,
                    message,
                    icon_url: None,
                    image_bytes: None,
                },
            };

            sender.send(result).ok();
        });
    }
}

/// Transfère les miniatures d’avatars dans les events Bevy.
fn poll_avatar_preset_thumb_results(
    avatar_preset_thumb_channel: Res<AvatarPresetThumbChannel>,
    mut events: EventWriter<AvatarPresetThumbEvent>,
) {
    while let Ok(result) = avatar_preset_thumb_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Transfère le chargement d’avatar distant dans les events Bevy.
fn poll_avatar_remote_load_results(
    avatar_remote_load_channel: Res<AvatarRemoteLoadChannel>,
    mut events: EventWriter<AvatarRemoteLoadEvent>,
) {
    while let Ok(result) = avatar_remote_load_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Applique l’avatar distant chargé au démarrage de la page.
fn handle_avatar_remote_load_result(
    mut events: EventReader<AvatarRemoteLoadEvent>,
    mut settings_state: ResMut<SettingsState>,
    mut images: ResMut<Assets<Image>>,
    mut logged_user: ResMut<LoggedUser>,
) {
    for event in events.read() {
        settings_state.avatar_remote_in_flight = false;
        if let Some(icon_url) = event.icon_url.clone() {
            settings_state.avatar_path_input = icon_url.clone();
            logged_user.avatar_path = icon_url;
        }
        let Some(bytes) = event.bytes.as_ref() else { continue };
        if let Ok(handle) = load_avatar_from_bytes(bytes, &mut images) {
            set_settings_avatar_handle(&mut settings_state, &mut images, handle);
        }
    }
}

/// Transfère les résultats d'upload d'avatar dans les events Bevy.
fn poll_avatar_upload_results(
    avatar_upload_channel: Res<AvatarUploadChannel>,
    mut events: EventWriter<AvatarUploadResultEvent>,
) {
    while let Ok(result) = avatar_upload_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Traite le résultat de l'upload d'avatar.
fn handle_avatar_upload_result(
    mut events: EventReader<AvatarUploadResultEvent>,
    mut settings_state: ResMut<SettingsState>,
    mut logged_user: ResMut<LoggedUser>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
) {
    for event in events.read() {
        if event.success {
            if let Some(ref icon_url) = event.icon_url {
                settings_state.avatar_path_input = icon_url.clone();
                logged_user.avatar_path = icon_url.clone();
                println!("[SETTINGS] Avatar uploadé: {}", icon_url);
            }
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = event.message.clone();
                *color = TextColor(Color::srgb(0.3, 1.0, 0.3));
            }
        } else {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = event.message.clone();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
        }
    }
}

/// Met à jour les miniatures affichées dans la popup.
fn handle_avatar_preset_thumb_result(
    mut events: EventReader<AvatarPresetThumbEvent>,
    mut images: ResMut<Assets<Image>>,
    mut settings_state: ResMut<SettingsState>,
    mut thumb_query: Query<(&PresetAvatarImage, &mut ImageNode)>,
) {
    for event in events.read() {
        let Some(bytes) = event.bytes.as_ref() else { continue };
        let cached = settings_state.avatar_preset_thumbs.get(&event.filename).cloned();
        let handle = if let Some(existing) = cached {
            existing
        } else {
            let Ok(new_handle) = load_avatar_from_bytes(bytes, &mut images) else { continue };
            settings_state.avatar_preset_thumbs.insert(event.filename.clone(), new_handle.clone());
            new_handle
        };

        for (image_marker, mut image_node) in &mut thumb_query {
            if image_marker.filename == event.filename {
                *image_node = ImageNode::new(handle.clone());
                break;
            }
        }
    }
}

/// Ouvre la popup des avatars prédéfinis et relance le chargement.
fn handle_open_preset_popup(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<PresetOpenButton>)>,
    mut popup_query: Query<&mut Visibility, With<PresetPopup>>,
    avatar_preset_list_channel: Res<AvatarPresetListChannel>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            for mut visibility in &mut popup_query {
                *visibility = Visibility::Visible;
            }
            request_avatar_presets(&avatar_preset_list_channel);
        }
    }
}

/// Ferme la popup des avatars prédéfinis.
fn handle_close_preset_popup(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<PresetCloseButton>)>,
    mut popup_query: Query<&mut Visibility, With<PresetPopup>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            for mut visibility in &mut popup_query {
                *visibility = Visibility::Hidden;
            }
        }
    }
}

/// Transfère la réponse d’application d’avatar dans les events Bevy.
fn poll_avatar_preset_apply_results(
    avatar_preset_apply_channel: Res<AvatarPresetApplyChannel>,
    mut events: EventWriter<AvatarPresetApplyEvent>,
) {
    while let Ok(result) = avatar_preset_apply_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Met à jour l’avatar affiché après sélection d’un preset.
fn handle_avatar_preset_apply_result(
    mut events: EventReader<AvatarPresetApplyEvent>,
    mut settings_state: ResMut<SettingsState>,
    mut images: ResMut<Assets<Image>>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
    mut logged_user: ResMut<LoggedUser>,
    mut popup_query: Query<&mut Visibility, With<PresetPopup>>,
) {
    for event in events.read() {
        if !event.success {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = event.message.clone();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
            continue;
        }

        if let Some(ref icon_url) = event.icon_url {
            settings_state.avatar_path_input = icon_url.clone();
            logged_user.avatar_path = icon_url.clone();
            println!("[SETTINGS] Avatar prédéfini appliqué: {}", icon_url);
        }

        if let Some(ref bytes) = event.image_bytes {
            match load_avatar_from_bytes(bytes, &mut images) {
                Ok(handle) => {
                    set_settings_avatar_handle(&mut settings_state, &mut images, handle);
                    if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                        **text = event.message.clone();
                        *color = TextColor(Color::srgb(0.3, 1.0, 0.3));
                    }
                    // Fermer la popup après sélection réussie
                    for mut visibility in &mut popup_query {
                        *visibility = Visibility::Hidden;
                    }
                }
                Err(message) => {
                    if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                        **text = message;
                        *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
                    }
                }
            }
        }
    }
}

/// Transfère les résultats de changement de mot de passe dans les events Bevy.
fn poll_password_results(
    password_channel: Res<PasswordChannel>,
    mut events: EventWriter<PasswordResultEvent>,
) {
    while let Ok(result) = password_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Affiche le résultat du changement de mot de passe.
fn handle_password_result(
    mut events: EventReader<PasswordResultEvent>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
    mut settings_state: ResMut<SettingsState>,
) {
    for event in events.read() {
        if event.success {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = event.message.clone();
                *color = TextColor(Color::srgb(0.3, 1.0, 0.3));
            }
            settings_state.password_input.clear();
        } else {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = event.message.clone();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
        }
    }
}

/// Transfère les résultats de changement de pseudo dans les events Bevy.
fn poll_username_results(
    username_channel: Res<UsernameChannel>,
    mut events: EventWriter<UsernameResultEvent>,
) {
    while let Ok(result) = username_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Affiche le résultat du changement de pseudo.
fn handle_username_result(
    mut events: EventReader<UsernameResultEvent>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
    mut logged_user: ResMut<LoggedUser>,
    settings_state: Res<SettingsState>,
) {
    for event in events.read() {
        if event.success {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = event.message.clone();
                *color = TextColor(Color::srgb(0.3, 1.0, 0.3));
            }
            // Mettre à jour le LoggedUser avec le nouveau pseudo
            logged_user.username = settings_state.username_input.trim().to_string();
        } else {
            if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = event.message.clone();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
        }
    }
}

/// Synchronise l’UI avec l’état des paramètres.
fn update_settings_ui(
    settings_state: Res<SettingsState>,
    mut text_query: ParamSet<(
        Query<(&mut Text, &InputText)>,
        Query<(&mut Text, &VolumeValueText)>,
    )>,
    mut volume_bar_query: Query<(&mut Node, &VolumeBarFill)>,
    mut avatar_query: Query<&mut ImageNode, With<AvatarPreview>>,
) {
    if !settings_state.is_changed() {
        return;
    }

    for (mut text, input_type) in &mut text_query.p0() {
        match input_type {
            InputText::Username => {
                let is_focused = settings_state.focused_field == Some(InputField::Username);
                let value = if settings_state.username_input.is_empty() {
                    if is_focused {
                        "".to_string()
                    } else {
                        "Entrer un pseudo...".to_string()
                    }
                } else {
                    settings_state.username_input.clone()
                };
                **text = value;
            }
            InputText::Password => {
                let is_focused = settings_state.focused_field == Some(InputField::Password);
                let value = if settings_state.password_input.is_empty() {
                    if is_focused {
                        "".to_string()
                    } else {
                        "Nouveau mot de passe...".to_string()
                    }
                } else {
                    "•".repeat(settings_state.password_input.chars().count())
                };
                **text = value;
            }
        }
    }

    for (mut text, label) in &mut text_query.p1() {
        let volume = volume_value(&settings_state, label.0);
        let percent = (volume * 100.0).round() as u32;
        **text = format!("{}%", percent);
    }

    for (mut node, bar) in &mut volume_bar_query {
        let volume = volume_value(&settings_state, bar.0);
        node.width = Val::Percent(volume * 100.0);
    }

    if let Some(handle) = &settings_state.avatar_handle {
        for mut image_node in &mut avatar_query {
            *image_node = ImageNode::new(handle.clone());
        }
    }
}

/// Retourne la valeur d’un volume en lecture.
fn volume_value(settings_state: &SettingsState, channel: AudioChannel) -> f32 {
    match channel {
        AudioChannel::Music => settings_state.music_volume,
        AudioChannel::Sfx => settings_state.sfx_volume,
    }
}

/// Retourne une référence mutable vers le volume demandé.
fn volume_mut(settings_state: &mut SettingsState, channel: AudioChannel) -> &mut f32 {
    match channel {
        AudioChannel::Music => &mut settings_state.music_volume,
        AudioChannel::Sfx => &mut settings_state.sfx_volume,
    }
}

/// Nettoie l’UI des paramètres lors de la sortie d’état.
fn cleanup_settings_ui(
    mut commands: Commands,
    query: Query<Entity, With<SettingsScreen>>,
    mut settings_state: ResMut<SettingsState>,
    mut images: ResMut<Assets<Image>>,
) {
    for entity in query.iter() {
        commands.entity(entity).try_despawn_recursive();
    }

    let placeholder = settings_state.placeholder_handle.clone();
    if let Some(handle) = settings_state.avatar_handle.take() {
        if Some(handle.clone()) != placeholder {
            images.remove(handle.id());
        }
    }

    for (_, handle) in settings_state.avatar_preset_thumbs.drain() {
        images.remove(handle.id());
    }
}

fn ensure_placeholder_avatar(
    settings_state: &mut SettingsState,
    images: &mut Assets<Image>,
) -> Handle<Image> {
    if let Some(handle) = settings_state.placeholder_handle.clone() {
        return handle;
    }
    let handle = create_placeholder_avatar(images);
    settings_state.placeholder_handle = Some(handle.clone());
    handle
}

fn set_settings_avatar_handle(
    settings_state: &mut SettingsState,
    images: &mut Assets<Image>,
    new_handle: Handle<Image>,
) {
    let placeholder = settings_state.placeholder_handle.clone();
    if let Some(old_handle) = settings_state.avatar_handle.take() {
        if Some(old_handle.clone()) != placeholder && old_handle != new_handle {
            images.remove(old_handle.id());
        }
    }
    settings_state.avatar_handle = Some(new_handle);
}

/// Génère un avatar de secours 1x1 pour éviter un sprite vide.
fn create_placeholder_avatar(images: &mut Assets<Image>) -> Handle<Image> {
    let rgba = [120, 130, 150, 255];
    let image = Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    images.add(image)
}

/// Charge un avatar depuis un chemin local.
fn load_avatar_from_path(path: &str, images: &mut Assets<Image>) -> Result<Handle<Image>, String> {
    if path.trim().is_empty() {
        return Err("Chemin d'image vide".to_string());
    }
    let bytes = std::fs::read(path)
        .map_err(|_| "Impossible de lire le fichier".to_string())?;
    let dynamic = image::load_from_memory(&bytes)
        .map_err(|_| "Format d'image invalide".to_string())?;
    let image = Image::from_dynamic(dynamic, true, RenderAssetUsages::RENDER_WORLD);
    Ok(images.add(image))
}

/// Charge un avatar depuis un tableau d’octets.
fn load_avatar_from_bytes(bytes: &[u8], images: &mut Assets<Image>) -> Result<Handle<Image>, String> {
    let dynamic = image::load_from_memory(bytes)
        .map_err(|_| "Format d'image invalide".to_string())?;
    let image = Image::from_dynamic(dynamic, true, RenderAssetUsages::RENDER_WORLD);
    Ok(images.add(image))
}

/// Transfère les résultats des paramètres audio dans les events Bevy.
fn poll_audio_settings_results(
    audio_settings_channel: Res<AudioSettingsChannel>,
    mut events: EventWriter<AudioSettingsResultEvent>,
) {
    while let Ok(result) = audio_settings_channel.receiver.try_recv() {
        events.send(result);
    }
}

/// Applique les paramètres audio chargés depuis le serveur.
fn handle_audio_settings_result(
    mut events: EventReader<AudioSettingsResultEvent>,
    mut settings_state: ResMut<SettingsState>,
    mut audio_settings: ResMut<AudioSettings>,
) {
    for event in events.read() {
        if event.success {
            // Mettre à jour avec les valeurs du serveur si présentes
            if let Some(music_volume) = event.music_volume {
                settings_state.music_volume = music_volume;
                audio_settings.music_volume = music_volume;
            }
            if let Some(sfx_volume) = event.sfx_volume {
                settings_state.sfx_volume = sfx_volume;
                audio_settings.sfx_volume = sfx_volume;
            }
            println!("[SETTINGS] Paramètres audio chargés: music={}, sfx={}", 
                     settings_state.music_volume, settings_state.sfx_volume);
        } else if !event.message.is_empty() {
            println!("[SETTINGS] Erreur paramètres audio: {}", event.message);
        }
    }
}
