use super::AppState;
use super::card_detail::SelectedCard;
use crate::client::network::{fetch_user_card_ids, fetch_all_cards, Card};
use crate::client::session;
use crate::components::card::CardComponent;
use crate::constants::BACKGROUND_DIRECTORY;
use crate::ui::components::navbar::spawn_navbar;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::WindowResized;
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::collections::HashSet;
use std::sync::OnceLock;

/// Runtime Tokio global partagé
static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn get_runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("collection-worker")
            .enable_all()
            .build()
            .unwrap()
    })
}

pub struct CollectionPlugin;

impl Plugin for CollectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UserCardsChannel>()
            .init_resource::<CollectionState>()
            .init_resource::<CollectionScrollTracking>()
            .add_systems(OnEnter(AppState::Collection), (setup_collection_ui, load_user_cards))
            .add_systems(Update, (poll_user_cards, refresh_collection_display, collection_scroll_system, update_background, card_click_system).run_if(in_state(AppState::Collection)))
            .add_systems(OnExit(AppState::Collection), cleanup_collection_ui);
    }
}

// ==================== Scroll Resources ====================

#[derive(Resource, Default)]
struct CollectionScrollTracking {
    last_position: Option<Vec2>,
}

#[derive(Component)]
struct ScrollableContainer {
    position: f32,
    max_scroll: f32,
}

#[derive(Component)]
struct ScrollableContent;

// ==================== Resources ====================

#[derive(Resource)]
struct UserCardsChannel {
    sender: Sender<UserCardsResult>,
    receiver: Receiver<UserCardsResult>,
}

impl Default for UserCardsChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

struct UserCardsResult {
    success: bool,
    owned_card_ids: Vec<i64>,
    all_cards: Vec<Card>,
}

#[derive(Resource, Default)]
struct CollectionState {
    is_loading: bool,
    cards_loaded: bool,
    owned_card_ids: HashSet<i64>,
    all_cards: Vec<Card>,
    needs_refresh: bool,
}

// ==================== Components ====================

#[derive(Component)]
struct CollectionScreen;

#[derive(Component)]
struct CollectionBackground;

#[derive(Component)]
struct OwnedCardsSection;

#[derive(Component)]
struct UnownedCardsSection;

#[derive(Component)]
struct CollectionCard;

#[derive(Component)]
struct LoadingIndicator;

#[derive(Component)]
struct OwnedCountText;

#[derive(Component)]
struct UnownedCountText;

// ==================== Systems ====================

fn load_user_cards(
    channel: Res<UserCardsChannel>,
    mut state: ResMut<CollectionState>,
) {
    // Reset state
    state.is_loading = true;
    state.cards_loaded = false;
    state.needs_refresh = false;
    
    let sender = channel.sender.clone();
    let token = session::load_token();
    
    println!("[COLLECTION] Chargement des données...");
    
    let rt = get_runtime();
    rt.spawn(async move {
        // Charger toutes les cartes d'abord
        let all_cards = match fetch_all_cards().await {
            Ok(cards) => {
                println!("[COLLECTION] {} cartes chargées", cards.len());
                cards
            }
            Err(e) => {
                println!("[COLLECTION] Erreur chargement cartes: {}", e);
                vec![]
            }
        };
        
        // Puis charger les cartes de l'utilisateur si connecté
        let owned_card_ids = if let Some(token) = token {
            match fetch_user_card_ids(&token).await {
                Ok(response) if response.success => {
                    println!("[COLLECTION] {} cartes possédées", response.owned_card_ids.len());
                    response.owned_card_ids
                }
                Ok(response) => {
                    println!("[COLLECTION] Erreur user cards: {:?}", response.message);
                    vec![]
                }
                Err(e) => {
                    println!("[COLLECTION] Erreur réseau user cards: {}", e);
                    vec![]
                }
            }
        } else {
            println!("[COLLECTION] Pas de token");
            vec![]
        };
        
        let _ = sender.send(UserCardsResult {
            success: !all_cards.is_empty(),
            owned_card_ids,
            all_cards,
        });
    });
}

fn poll_user_cards(
    channel: Res<UserCardsChannel>,
    mut state: ResMut<CollectionState>,
) {
    while let Ok(result) = channel.receiver.try_recv() {
        state.is_loading = false;
        state.cards_loaded = true;
        
        if result.success {
            state.owned_card_ids = result.owned_card_ids.into_iter().collect();
            state.all_cards = result.all_cards;
        } else {
            state.owned_card_ids.clear();
            state.all_cards.clear();
        }
        
        state.needs_refresh = true;
    }
}

fn setup_collection_ui(
    mut commands: Commands,
    window_query: Query<&Window>,
    asset_server: Res<AssetServer>,
) {
    let window = window_query.single();
    let is_mobile = window.width() < 600.0;
    let is_tablet = window.width() >= 600.0 && window.width() < 900.0;
    
    let image_name = if is_mobile {
        "background-vertical-9_16e.png"
    } else if is_tablet {
        "background-vertical-9_16e.png"
    } else {
        "background.png"
    };
    
    let image_path = format!("{}{}", BACKGROUND_DIRECTORY, image_name);

    // Background (z-index négatif pour être derrière tout)
    commands.spawn((
        ImageNode {
            image: asset_server.load(&image_path),
            ..default()
        },
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        GlobalZIndex(-10),
        CollectionScreen,
        CollectionBackground,
    ));
    
    // Camera
    commands.spawn((Camera2d, CollectionScreen));

    // Main container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            CollectionScreen,
        ))
        .with_children(|parent| {
            // Header avec background + icône COLLECTION
            parent.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(100.0),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|header| {
                header.spawn((
                    ImageNode {
                        image: asset_server.load("ui/header/header_background.png"),
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    ZIndex(-1),
                ));
                header.spawn((
                    ImageNode {
                        image: asset_server.load("ui/header/collection.png"),
                        ..default()
                    },
                    Node {
                        width: Val::Px(280.0),
                        aspect_ratio: Some(3.5),
                        ..default()
                    },
                ));
            });

            // Scrollable area (reste de l'espace - navbar prend 17%)
            parent.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    min_height: Val::Px(0.0),
                    ..default()
                },
                ScrollableContainer {
                    position: 0.0,
                    max_scroll: 2000.0,
                },
            ))
            .with_children(|scroll_area| {
                // Scrollable content wrapper
                scroll_area.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        max_width: Val::Px(800.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(20.0)),
                        position_type: PositionType::Relative,
                        top: Val::Px(0.0),
                        ..default()
                    },
                    ScrollableContent,
                )).with_children(|content| {
                // Loading indicator (shown while loading)
                content.spawn((
                    Text::new("Chargement des cartes..."),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
                    Node {
                        margin: UiRect::bottom(Val::Px(20.0)),
                        ..default()
                    },
                    LoadingIndicator,
                    Visibility::Visible,
                ));

                // ==================== OWNED CARDS SECTION ====================
                content.spawn((
                    Text::new("Cartes Obtenues (0)"),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.2, 0.8, 0.2)),
                    Node {
                        margin: UiRect::bottom(Val::Px(15.0)),
                        ..default()
                    },
                    OwnedCountText,
                ));

                // Owned cards container
                content.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(15.0),
                        row_gap: Val::Px(15.0),
                        margin: UiRect::bottom(Val::Px(40.0)),
                        min_height: Val::Px(50.0),
                        ..default()
                    },
                    OwnedCardsSection,
                ));

                // ==================== UNOWNED CARDS SECTION ====================
                content.spawn((
                    Text::new("Cartes Non Acquises (0)"),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.8, 0.3, 0.3)),
                    Node {
                        margin: UiRect::bottom(Val::Px(15.0)),
                        ..default()
                    },
                    UnownedCountText,
                ));

                // Unowned cards container
                content.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(15.0),
                        row_gap: Val::Px(15.0),
                        padding: UiRect::bottom(Val::Px(50.0)),
                        min_height: Val::Px(50.0),
                        ..default()
                    },
                    UnownedCardsSection,
                ));
            });
            }); // Fin scroll_area

            // Navbar (en dehors de la zone scrollable)
            spawn_navbar(parent, &asset_server);
        });
}

fn refresh_collection_display(
    mut commands: Commands,
    mut state: ResMut<CollectionState>,
    asset_server: Res<AssetServer>,
    owned_section_query: Query<Entity, With<OwnedCardsSection>>,
    unowned_section_query: Query<Entity, With<UnownedCardsSection>>,
    loading_query: Query<Entity, With<LoadingIndicator>>,
    mut owned_text_query: Query<&mut Text, (With<OwnedCountText>, Without<UnownedCountText>)>,
    mut unowned_text_query: Query<&mut Text, (With<UnownedCountText>, Without<OwnedCountText>)>,
    existing_cards: Query<Entity, With<CollectionCard>>,
) {
    if !state.needs_refresh {
        return;
    }
    state.needs_refresh = false;
    
    println!("[COLLECTION] Rafraîchissement de l'affichage...");
    println!("[COLLECTION] {} cartes totales, {} possédées", state.all_cards.len(), state.owned_card_ids.len());

    // Hide loading indicator
    for entity in loading_query.iter() {
        commands.entity(entity).insert(Visibility::Hidden);
    }

    // Clear existing cards
    for entity in existing_cards.iter() {
        commands.entity(entity).despawn_recursive();
    }

    // Separate owned and unowned
    let mut owned_cards = vec![];
    let mut unowned_cards = vec![];
    
    for card in &state.all_cards {
        if state.owned_card_ids.contains(&card.id) {
            owned_cards.push(card.clone());
        } else {
            unowned_cards.push(card.clone());
        }
    }

    // Update count texts
    for mut text in owned_text_query.iter_mut() {
        **text = format!("Cartes Obtenues ({})", owned_cards.len());
    }
    for mut text in unowned_text_query.iter_mut() {
        **text = format!("Cartes Non Acquises ({})", unowned_cards.len());
    }

    // Spawn owned cards
    if let Ok(owned_section) = owned_section_query.get_single() {
        commands.entity(owned_section).with_children(|parent| {
            if owned_cards.is_empty() {
                parent.spawn((
                    Text::new("Aucune carte obtenue"),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
                    CollectionCard,
                ));
            } else {
                for card in &owned_cards {
                    spawn_card_entity(parent, &asset_server, card, true);
                }
            }
        });
    }

    // Spawn unowned cards
    if let Ok(unowned_section) = unowned_section_query.get_single() {
        commands.entity(unowned_section).with_children(|parent| {
            if unowned_cards.is_empty() {
                parent.spawn((
                    Text::new("Toutes les cartes sont acquises !"),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
                    CollectionCard,
                ));
            } else {
                for card in &unowned_cards {
                    spawn_card_entity(parent, &asset_server, card, false);
                }
            }
        });
    }
}

/// Spawn a card UI entity
fn spawn_card_entity(
    parent: &mut ChildBuilder,
    asset_server: &Res<AssetServer>,
    card: &crate::client::network::Card,
    is_owned: bool,
) {
    // Couleur de bordure selon la rareté
    let rarity_border = match card.rarity.as_str() {
        "legendary" => Color::srgb(1.0, 0.84, 0.0),
        "epic" => Color::srgb(0.6, 0.2, 0.8),
        "rare" => Color::srgb(0.2, 0.6, 1.0),
        _ => Color::srgb(0.6, 0.6, 0.6),
    };

    let opacity = if is_owned { 1.0 } else { 0.5 };

    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(110.0),
                height: Val::Px(150.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::End,
                border: UiRect::all(Val::Px(3.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, opacity)),
            BorderColor(rarity_border.with_alpha(opacity)),
            BorderRadius::all(Val::Px(10.0)),
            CardComponent::new(card.id, is_owned),
            CollectionCard,
        ))
        .with_children(|card_container| {
            // Card image as background (full card)
            if let Some(ref path) = card.icon_path {
                card_container.spawn((
                    ImageNode {
                        image: asset_server.load(path),
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(85.0),
                        top: Val::Px(0.0),
                        ..default()
                    },
                ));
            }

            // Bottom text area
            card_container.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::new(Val::Px(5.0), Val::Px(5.0), Val::Px(4.0), Val::Px(6.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7 * opacity)),
            )).with_children(|text_area| {
                text_area.spawn((
                    Text::new(&card.label),
                    TextFont {
                        font: asset_server.load("fonts/Roboto-Regular.ttf"),
                        font_size: 11.0,
                        ..default()
                    },
                    TextColor(Color::srgba(1.0, 1.0, 1.0, opacity)),
                ));
            });

            // Lock icon for unowned cards
            if !is_owned {
                card_container.spawn((
                    ImageNode {
                        image: asset_server.load("images/icons/padlock.png"),
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Px(32.0),
                        height: Val::Px(32.0),
                        top: Val::Percent(35.0),
                        left: Val::Percent(35.0),
                        ..default()
                    },
                ));
            }
        });
}

fn collection_scroll_system(
    mut mouse_wheel_events: EventReader<MouseWheel>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut cursor_evr: EventReader<CursorMoved>,
    mut scroll_tracking: ResMut<CollectionScrollTracking>,
    mut container_query: Query<(&mut ScrollableContainer, &Children)>,
    mut content_query: Query<&mut Node, With<ScrollableContent>>,
    window_query: Query<&Window>,
    state: Res<CollectionState>,
) {
    let mut scroll_delta = 0.0;

    // Mouse wheel scroll
    for event in mouse_wheel_events.read() {
        scroll_delta += event.y * 30.0;
    }

    // Get current cursor/touch position
    let mut current_pos = None;
    if let Some(cursor) = cursor_evr.read().last() {
        current_pos = Some(cursor.position);
    }
    if let Some(touch) = touches.first_pressed_position() {
        current_pos = Some(touch);
    }

    // Drag scrolling (mouse or touch)
    let is_dragging = mouse_button.pressed(MouseButton::Left) || touches.iter().next().is_some();
    
    if is_dragging {
        if let Some(pos) = current_pos {
            if let Some(last) = scroll_tracking.last_position {
                scroll_delta += pos.y - last.y;
            }
            scroll_tracking.last_position = Some(pos);
        }
    } else {
        scroll_tracking.last_position = None;
    }

    if scroll_delta != 0.0 {
        let window = window_query.single();
        let window_height = window.height();
        let window_width = window.width();
        
        // Calculate content height based on number of cards
        // Card height: 150px, gap: 15px, cards per row depends on width
        let card_width = 110.0 + 15.0; // card + gap
        let max_content_width = 800.0_f32.min(window_width - 40.0);
        let cards_per_row = (max_content_width / card_width).floor().max(1.0) as usize;
        
        let total_cards = state.all_cards.len();
        let rows = (total_cards as f32 / cards_per_row as f32).ceil();
        
        // Header (title + sections) ~350px + card rows * (card height 150 + gap 15) + extra padding
        let estimated_content_height = 350.0 + rows * 165.0 + 80.0;
        
        // Visible height is 83% of window (scroll area height)
        let visible_height = window_height * 0.83;
        
        let max_scroll = (estimated_content_height - visible_height).max(0.0);
        
        for (mut container, children) in &mut container_query {
            container.max_scroll = max_scroll;
            
            // Update scroll position (clamped between 0 and -max_scroll)
            container.position += scroll_delta;
            container.position = container.position.min(0.0).max(-max_scroll);
            
            for &child in children.iter() {
                if let Ok(mut content_node) = content_query.get_mut(child) {
                    content_node.top = Val::Px(container.position);
                }
            }
        }
    }
}

fn update_background(
    mut resize_events: EventReader<WindowResized>,
    window_query: Query<&Window>,
    mut bg_query: Query<&mut ImageNode, With<CollectionBackground>>,
    asset_server: Res<AssetServer>,
) {
    let Some(last_resize) = resize_events.read().last() else {
        return;
    };
    let window = window_query.single();
    let is_mobile = window.width() < 600.0;
    let is_tablet = window.width() >= 600.0 && window.width() < 900.0;
    
    let image_name = if is_mobile || is_tablet {
        "background-vertical-9_16e.png"
    } else {
        "background.png"
    };
    
    let image_path = format!("{}{}", BACKGROUND_DIRECTORY, image_name);
    
    for mut bg in &mut bg_query {
        let new_image = asset_server.load(&image_path);
        if bg.image.id() != new_image.id() {
            bg.image = new_image;
        }
    }
}

/// Système de clic sur une carte - navigue vers la page de détail
fn card_click_system(
    mut interaction_query: Query<
        (&Interaction, &CardComponent, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    state: Res<CollectionState>,
    mut selected_card: ResMut<SelectedCard>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, card_component, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                // Trouver la carte correspondante dans la liste
                if let Some(card) = state.all_cards.iter().find(|c| c.id == card_component.card_id) {
                    println!("[COLLECTION] Carte cliquée: {} (id: {})", card.label, card.id);
                    
                    // Stocker la carte sélectionnée dans la ressource
                    selected_card.card = Some(card.clone());
                    selected_card.is_owned = card_component.is_owned;
                    
                    // Naviguer vers la page de détail
                    next_state.set(AppState::CardDetail);
                }
            }
            Interaction::Hovered => {
                // Effet de survol - éclaircir légèrement
                let opacity = if card_component.is_owned { 1.0 } else { 0.5 };
                *bg_color = BackgroundColor(Color::srgba(0.2, 0.2, 0.25, opacity));
            }
            Interaction::None => {
                // Retour à la couleur normale
                let opacity = if card_component.is_owned { 1.0 } else { 0.5 };
                *bg_color = BackgroundColor(Color::srgba(0.1, 0.1, 0.15, opacity));
            }
        }
    }
}

fn cleanup_collection_ui(
    mut commands: Commands, 
    query: Query<Entity, With<CollectionScreen>>,
    mut state: ResMut<CollectionState>,
    mut scroll_tracking: ResMut<CollectionScrollTracking>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    // Reset state for next time
    state.is_loading = false;
    state.cards_loaded = false;
    state.needs_refresh = false;
    scroll_tracking.last_position = None;
}
