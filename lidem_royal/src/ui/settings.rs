use super::{AppState, LoggedUser};
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use crate::client::{network, session};
use crossbeam_channel::{unbounded, Receiver, Sender};
use rfd::FileDialog;
use std::sync::OnceLock;

const INPUT_BG: Color = Color::srgb(0.12, 0.14, 0.22);
const INPUT_BG_FOCUS: Color = Color::srgb(0.18, 0.22, 0.35);
const ACCENT_GOLD: Color = Color::srgb(0.95, 0.82, 0.45);

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsState>()
            .init_resource::<AudioSettings>()
            .init_resource::<PasswordChannel>()
            .add_event::<PasswordResultEvent>()
            .add_systems(OnEnter(AppState::Settings), setup_settings_ui)
            .add_systems(
                Update,
                (
                    handle_back_button,
                    handle_save_button,
                    handle_input_click,
                    handle_text_input,
                    update_input_visual_state,
                    handle_volume_buttons,
                    handle_avatar_pick_button,
                    update_settings_ui,
                    poll_password_results,
                    handle_password_result,
                )
                    .run_if(in_state(AppState::Settings)),
            )
            .add_systems(OnExit(AppState::Settings), cleanup_settings_ui);
    }
}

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

#[derive(Component)]
struct SettingsScreen;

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

#[derive(Component)]
struct SettingsStatusMessage;

#[derive(Event, Clone)]
struct PasswordResultEvent {
    success: bool,
    message: String,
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
struct SettingsState {
    username_input: String,
    avatar_path_input: String,
    password_input: String,
    avatar_handle: Option<Handle<Image>>,
    focused_field: Option<InputField>,
    music_volume: f32,
    sfx_volume: f32,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            username_input: String::new(),
            avatar_path_input: String::new(),
            password_input: String::new(),
            avatar_handle: None,
            focused_field: None,
            music_volume: 0.5,
            sfx_volume: 0.5,
        }
    }
}

#[derive(Resource)]
struct AudioSettings {
    music_volume: f32,
    sfx_volume: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music_volume: 0.5,
            sfx_volume: 0.5,
        }
    }
}

fn setup_settings_ui(
    mut commands: Commands,
    mut settings_state: ResMut<SettingsState>,
    logged_user: Res<LoggedUser>,
    audio_settings: Res<AudioSettings>,
    mut images: ResMut<Assets<Image>>,
) {
    settings_state.username_input = logged_user.username.clone();
    settings_state.avatar_path_input = logged_user.avatar_path.clone();
    settings_state.password_input.clear();
    settings_state.focused_field = Some(InputField::Username);
    settings_state.music_volume = audio_settings.music_volume;
    settings_state.sfx_volume = audio_settings.sfx_volume;
    settings_state.avatar_handle = load_avatar_from_path(&settings_state.avatar_path_input, &mut images)
        .ok()
        .or_else(|| Some(create_placeholder_avatar(&mut images)));

    commands.spawn((Camera2d, SettingsScreen));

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
                Text::new("Parametres"),
                TextFont {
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
                "Pseudo",
                InputField::Username,
                InputText::Username,
            );

            parent.spawn((
                Text::new("Avatar"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.9, 0.95)),
                Node {
                    margin: UiRect::top(Val::Px(12.0)),
                    ..default()
                },
            ));

            spawn_avatar_picker(parent, settings_state.avatar_handle.clone());

            spawn_input_row(
                parent,
                "Modifier le mot de passe",
                InputField::Password,
                InputText::Password,
            );

            parent.spawn((
                Text::new("Audio"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::top(Val::Px(24.0)),
                    ..default()
                },
            ));

            spawn_volume_controls(parent, "Musique", AudioChannel::Music);
            spawn_volume_controls(parent, "Effets", AudioChannel::Sfx);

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
                            font_size: 18.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            parent.spawn((
                Text::new(""),
                TextFont {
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
}

fn spawn_input_row(
    parent: &mut ChildBuilder,
    label: &str,
    field: InputField,
    text_type: InputText,
) {
    parent.spawn((
        Text::new(label),
        TextFont {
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
                ..default()
            },
            BackgroundColor(INPUT_BG),
            SettingsScreen,
            field,
        ))
        .with_children(|input| {
            input.spawn((
                Text::new(""),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                text_type,
            ));
        });
}

fn spawn_avatar_picker(parent: &mut ChildBuilder, avatar_handle: Option<Handle<Image>>) {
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
                    AvatarPickButton,
                ))
                .with_children(|button| {
                    button.spawn((
                        Text::new("Choisir..."),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

fn spawn_volume_controls(parent: &mut ChildBuilder, label: &str, channel: AudioChannel) {
    parent.spawn((
        Text::new(label),
        TextFont {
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
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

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

fn handle_save_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<SaveButton>)>,
    mut logged_user: ResMut<LoggedUser>,
    mut audio_settings: ResMut<AudioSettings>,
    settings_state: Res<SettingsState>,
    password_channel: Res<PasswordChannel>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.5, 0.5, 0.5));
                logged_user.username = settings_state.username_input.trim().to_string();
                logged_user.avatar_path = settings_state.avatar_path_input.trim().to_string();
                audio_settings.music_volume = settings_state.music_volume;
                audio_settings.sfx_volume = settings_state.sfx_volume;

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

fn handle_input_click(
    mut interaction_query: Query<(&Interaction, &InputField), Changed<Interaction>>,
    mut settings_state: ResMut<SettingsState>,
) {
    for (interaction, field) in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            settings_state.focused_field = Some(*field);
        }
    }
}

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

fn update_input_visual_state(
    mut input_query: Query<(&InputField, &mut BackgroundColor)>,
    settings_state: Res<SettingsState>,
) {
    for (field, mut color) in &mut input_query {
        if Some(*field) == settings_state.focused_field {
            *color = BackgroundColor(INPUT_BG_FOCUS);
        } else {
            *color = BackgroundColor(INPUT_BG);
        }
    }
}

fn handle_volume_buttons(
    mut down_query: Query<(&Interaction, &VolumeDownButton), Changed<Interaction>>,
    mut up_query: Query<(&Interaction, &VolumeUpButton), Changed<Interaction>>,
    mut settings_state: ResMut<SettingsState>,
) {
    for (interaction, button) in &mut down_query {
        if *interaction == Interaction::Pressed {
            let volume = volume_mut(&mut settings_state, button.0);
            *volume = (*volume - 0.05).clamp(0.0, 1.0);
        }
    }
    for (interaction, button) in &mut up_query {
        if *interaction == Interaction::Pressed {
            let volume = volume_mut(&mut settings_state, button.0);
            *volume = (*volume + 0.05).clamp(0.0, 1.0);
        }
    }
}

fn handle_avatar_pick_button(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<AvatarPickButton>)>,
    mut settings_state: ResMut<SettingsState>,
    mut images: ResMut<Assets<Image>>,
    mut status_query: Query<(&mut Text, &mut TextColor), With<SettingsStatusMessage>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            if let Some(path) = FileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg"])
                .pick_file()
            {
                let path_string = path.display().to_string();
                settings_state.avatar_path_input = path_string.clone();
                match load_avatar_from_path(&path_string, &mut images) {
                    Ok(handle) => {
                        settings_state.avatar_handle = Some(handle);
                        if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                            **text = "Avatar mis à jour".to_string();
                            *color = TextColor(Color::srgb(0.3, 1.0, 0.3));
                        }
                    }
                    Err(message) => {
                        if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                            **text = message;
                            *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
                        }
                    }
                }
            } else if let Ok((mut text, mut color)) = status_query.get_single_mut() {
                **text = "Sélection annulée ou accès refusé".to_string();
                *color = TextColor(Color::srgb(1.0, 0.35, 0.35));
            }
        }
    }
}

fn poll_password_results(
    password_channel: Res<PasswordChannel>,
    mut events: EventWriter<PasswordResultEvent>,
) {
    while let Ok(result) = password_channel.receiver.try_recv() {
        events.send(result);
    }
}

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
        }
    }
}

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
                let value = if settings_state.username_input.is_empty() {
                    "Entrer un pseudo...".to_string()
                } else {
                    settings_state.username_input.clone()
                };
                **text = value;
            }
            InputText::Password => {
                let value = if settings_state.password_input.is_empty() {
                    "Nouveau mot de passe...".to_string()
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

fn volume_value(settings_state: &SettingsState, channel: AudioChannel) -> f32 {
    match channel {
        AudioChannel::Music => settings_state.music_volume,
        AudioChannel::Sfx => settings_state.sfx_volume,
    }
}

fn volume_mut(settings_state: &mut SettingsState, channel: AudioChannel) -> &mut f32 {
    match channel {
        AudioChannel::Music => &mut settings_state.music_volume,
        AudioChannel::Sfx => &mut settings_state.sfx_volume,
    }
}

fn cleanup_settings_ui(mut commands: Commands, query: Query<Entity, With<SettingsScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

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
