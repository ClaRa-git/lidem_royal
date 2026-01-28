use super::AppState;
use crate::client::network::{fetch_user_card_ids, fetch_all_cards, Card};
use crate::client::session;
use crate::components::card::CardComponent;
use crate::constants::BACKGROUND_DIRECTORY;
use bevy::prelude::*;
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
            .add_systems(OnEnter(AppState::Collection), (setup_collection_ui, load_user_cards))
            .add_systems(Update, (poll_user_cards, refresh_collection_display).run_if(in_state(AppState::Collection)))
            .add_systems(OnExit(AppState::Collection), cleanup_collection_ui);
    }
}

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
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(20.0)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            CollectionScreen,
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("Collection"),
                TextFont {
                    font: asset_server.load("fonts/Roboto-Regular.ttf"),
                    font_size: 40.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            // Loading indicator (shown while loading)
            parent.spawn((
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
                Visibility::Visible, // Visible au démarrage, caché après chargement
            ));

            // ==================== OWNED CARDS SECTION ====================
            parent.spawn((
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
            parent.spawn((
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
            parent.spawn((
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
            parent.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(15.0),
                    row_gap: Val::Px(15.0),
                    margin: UiRect::bottom(Val::Px(20.0)),
                    min_height: Val::Px(50.0),
                    ..default()
                },
                UnownedCardsSection,
            ));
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
    // Couleur de fond selon la rareté
    let rarity_color = match card.rarity.as_str() {
        "legendary" => Color::srgba(1.0, 0.84, 0.0, 0.3),
        "epic" => Color::srgba(0.6, 0.2, 0.8, 0.3),
        "rare" => Color::srgba(0.2, 0.4, 0.8, 0.3),
        _ => Color::srgba(0.5, 0.5, 0.5, 0.3),
    };

    let opacity = if is_owned { 1.0 } else { 0.5 };

    parent
        .spawn((
            Node {
                width: Val::Px(120.0),
                height: Val::Px(160.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(rarity_color.with_alpha(rarity_color.alpha() * opacity)),
            BorderColor(if is_owned {
                Color::srgba(1.0, 1.0, 1.0, 0.8)
            } else {
                Color::srgba(0.5, 0.5, 0.5, 0.5)
            }),
            BorderRadius::all(Val::Px(10.0)),
            CardComponent::new(card.id, is_owned),
            CollectionCard,
        ))
        .with_children(|card_container| {
            // Elixir cost
            card_container.spawn((
                Text::new(format!("{}", card.elixir_cost)),
                TextFont {
                    font: asset_server.load("fonts/Roboto-Regular.ttf"),
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgba(0.8, 0.2, 0.8, opacity)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(5.0),
                    left: Val::Px(8.0),
                    ..default()
                },
            ));

            // Card image or placeholder
            if let Some(ref path) = card.icon_path {
                card_container.spawn((
                    ImageNode {
                        image: asset_server.load(path),
                        ..default()
                    },
                    Node {
                        width: Val::Px(80.0),
                        height: Val::Px(80.0),
                        margin: UiRect::top(Val::Px(20.0)),
                        ..default()
                    },
                ));
            } else {
                card_container.spawn((
                    Node {
                        width: Val::Px(80.0),
                        height: Val::Px(80.0),
                        margin: UiRect::top(Val::Px(20.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.3, 0.3, 0.3, 0.5 * opacity)),
                    BorderRadius::all(Val::Px(5.0)),
                ));
            }

            // Card name
            card_container.spawn((
                Text::new(&card.label),
                TextFont {
                    font: asset_server.load("fonts/Roboto-Regular.ttf"),
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgba(1.0, 1.0, 1.0, opacity)),
                Node {
                    margin: UiRect::top(Val::Px(5.0)),
                    ..default()
                },
            ));

            // Lock overlay for unowned cards
            if !is_owned {
                card_container.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
                    BorderRadius::all(Val::Px(10.0)),
                )).with_children(|overlay| {
                    overlay.spawn((
                        Text::new("🔒"),
                        TextFont {
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.7)),
                    ));
                });
            }
        });
}

fn cleanup_collection_ui(
    mut commands: Commands, 
    query: Query<Entity, With<CollectionScreen>>,
    mut state: ResMut<CollectionState>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
    
    // Reset state for next time
    state.is_loading = false;
    state.cards_loaded = false;
    state.needs_refresh = false;
}
