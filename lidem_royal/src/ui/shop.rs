use bevy::prelude::*;
use crate::client::network;
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::sync::OnceLock;

/// Runtime Tokio global partagé
static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn get_runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("shop-worker")
            .enable_all()
            .build()
            .unwrap()
    })
}

/// Plugin gérant la vue boutique
pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShopState>()
            .init_resource::<ShopDataChannel>()
            .add_event::<ShopDataEvent>()
            .add_systems(OnEnter(super::AppState::Shop), (setup_shop_ui, load_shop_data))
            .add_systems(
                Update,
                (
                    handle_filter_buttons,
                    handle_back_button,
                    poll_shop_data,
                    handle_shop_data_loaded,
                    rebuild_shop_ui_on_data_change,
                )
                    .run_if(in_state(super::AppState::Shop)),
            )
            .add_systems(OnExit(super::AppState::Shop), cleanup_shop_ui);
    }
}

// Couleurs du thème
const BG_DARK: Color = Color::srgb(0.15, 0.18, 0.25);
const PANEL_BG: Color = Color::srgb(0.20, 0.24, 0.32);
const PANEL_BORDER: Color = Color::srgb(0.35, 0.42, 0.58);
const TEXT_WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
const TEXT_GOLD: Color = Color::srgb(1.0, 0.85, 0.35);
const BUTTON_ACTIVE: Color = Color::srgb(0.35, 0.65, 0.88);
const BUTTON_INACTIVE: Color = Color::srgb(0.25, 0.30, 0.40);

/// Composant marquant l'écran boutique
#[derive(Component)]
struct ShopScreen;

/// Composant pour le bouton retour
#[derive(Component)]
struct BackButton;

/// Types de filtres pour les cartes
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum CardFilter {
    All,
    Troop,
    Building,
    Spell,
}

/// Resource pour l'état de la boutique
#[derive(Resource)]
struct ShopState {
    current_filter: CardFilter,
    cards: Vec<network::Card>,
    is_loading: bool,
}

impl Default for ShopState {
    fn default() -> Self {
        Self {
            current_filter: CardFilter::All,
            cards: Vec::new(),
            is_loading: true,
        }
    }
}

/// Event pour les données chargées
#[derive(Event)]
struct ShopDataEvent {
    cards: Vec<network::Card>,
}

/// Resource pour le channel de données
#[derive(Resource)]
struct ShopDataChannel {
    sender: Sender<ShopDataEvent>,
    receiver: Receiver<ShopDataEvent>,
}

impl Default for ShopDataChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

impl Default for CardFilter {
    fn default() -> Self {
        CardFilter::All
    }
}

impl CardFilter {
    fn to_api_type(&self) -> Option<String> {
        match self {
            CardFilter::All => None,
            CardFilter::Troop => Some("Troop".to_string()),
            CardFilter::Building => Some("Building".to_string()),
            CardFilter::Spell => Some("Spell".to_string()),
        }
    }
}

fn setup_shop_ui(mut commands: Commands, asset_server: Res<AssetServer>, shop_state: Res<ShopState>) {
    let font = asset_server.load("fonts/Roboto-Regular.ttf");

    // Camera
    commands.spawn((Camera2d, ShopScreen));

    // Root container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(BG_DARK),
            ShopScreen,
        ))
        .with_children(|parent| {
            // ============================================
            // HEADER avec titre et bouton retour
            // ============================================
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(80.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(20.0)),
                    ..default()
                })
                .with_children(|parent| {
                    // Bouton retour
                    parent
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(100.0),
                                height: Val::Px(50.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(BUTTON_INACTIVE),
                            BorderRadius::all(Val::Px(10.0)),
                            BackButton,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("← Retour"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 18.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                            ));
                        });

                    // Titre
                    parent.spawn((
                        Text::new("BOUTIQUE"),
                        TextFont {
                            font: font.clone(),
                            font_size: 36.0,
                            ..default()
                        },
                        TextColor(TEXT_GOLD),
                    ));

                    // Espace vide pour équilibrer
                    parent.spawn(Node {
                        width: Val::Px(100.0),
                        ..default()
                    });
                });

            // ============================================
            // FILTRES (All, Troop, Building, Spell)
            // ============================================
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(70.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(15.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    ..default()
                })
                .with_children(|parent| {
                    spawn_filter_button(parent, "Tout", CardFilter::All, font.clone());
                    spawn_filter_button(parent, "Troupes", CardFilter::Troop, font.clone());
                    spawn_filter_button(parent, "Bâtiments", CardFilter::Building, font.clone());
                    spawn_filter_button(parent, "Sorts", CardFilter::Spell, font.clone());
                });

            // ============================================
            // ZONE DE SCROLL pour les cartes
            // ============================================
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        padding: UiRect::all(Val::Px(20.0)),
                        ..default()
                    },
                    BackgroundColor(BG_DARK),
                ))
                .with_children(|parent| {
                    if shop_state.is_loading {
                        // Message de chargement
                        parent.spawn((
                            Text::new("Chargement des cartes..."),
                            TextFont {
                                font: font.clone(),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(TEXT_WHITE),
                        ));
                    } else {
                        // Grid de cartes
                        parent
                            .spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                row_gap: Val::Px(20.0),
                                column_gap: Val::Px(20.0),
                                justify_content: JustifyContent::Center,
                                ..default()
                            })
                            .with_children(|parent| {
                                for card in &shop_state.cards {
                                    spawn_card_item(parent, card, &asset_server, font.clone());
                                }
                            });
                    }
                });
        });
}

fn spawn_filter_button(
    parent: &mut ChildBuilder,
    label: &str,
    filter: CardFilter,
    font: Handle<Font>,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(120.0),
                height: Val::Px(50.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BUTTON_INACTIVE),
            BorderRadius::all(Val::Px(10.0)),
            filter,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(label),
                TextFont {
                    font,
                    font_size: 16.0,
                    ..default()
                },
                TextColor(TEXT_WHITE),
            ));
        });
}

fn spawn_card_item(
    parent: &mut ChildBuilder,
    card: &network::Card,
    asset_server: &AssetServer,
    font: Handle<Font>,
) {
    // Calculer le prix basé sur la rareté
    let gold_cost = match card.rarity.as_str() {
        "Common" => 100,
        "Rare" => 250,
        "Epic" => 500,
        "Legendary" => 1000,
        _ => 200,
    };
    
    parent
        .spawn((
            Node {
                width: Val::Px(200.0),
                height: Val::Px(320.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderRadius::all(Val::Px(15.0)),
            BorderColor(PANEL_BORDER),
        ))
        .with_children(|parent| {
            // Image de la carte
            let icon_path = card.icon_path.clone().unwrap_or_else(|| "ui/logo.png".to_string());
            parent.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(120.0),
                    margin: UiRect::bottom(Val::Px(10.0)),
                    ..default()
                },
                ImageNode::new(asset_server.load(&icon_path)),
            ));

            // Nom de la carte
            parent.spawn((
                Text::new(&card.label),
                TextFont {
                    font: font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(TEXT_WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                },
            ));

            // Type et Rareté
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn((
                        Text::new(&card.rarity),
                        TextFont {
                            font: font.clone(),
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(get_rarity_color(&card.rarity)),
                    ));

                    parent.spawn((
                        Text::new(&card.card_type),
                        TextFont {
                            font: font.clone(),
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(TEXT_WHITE),
                    ));
                });

            // Stats (HP/Damage si disponibles)
            if let Some(health) = card.health {
                parent.spawn((
                    Text::new(format!("❤️ {}", health)),
                    TextFont {
                        font: font.clone(),
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.4, 0.4)),
                    Node {
                        margin: UiRect::bottom(Val::Px(4.0)),
                        ..default()
                    },
                ));
            }

            if let Some(damage) = card.damage {
                parent.spawn((
                    Text::new(format!("⚔️ {}", damage)),
                    TextFont {
                        font: font.clone(),
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.6, 0.0)),
                    Node {
                        margin: UiRect::bottom(Val::Px(4.0)),
                        ..default()
                    },
                ));
            }

            // Coût en élixir
            parent.spawn((
                Text::new(format!("⚡ Élixir: {}", card.elixir_cost)),
                TextFont {
                    font: font.clone(),
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.4, 0.9)),
                Node {
                    margin: UiRect::bottom(Val::Px(12.0)),
                    ..default()
                },
            ));

            // Bouton d'achat
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(40.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(BUTTON_ACTIVE),
                    BorderRadius::all(Val::Px(8.0)),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new(format!("🪙 {} OR", gold_cost)),
                        TextFont {
                            font: font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(TEXT_GOLD),
                    ));
                });
        });
}

fn get_rarity_color(rarity: &str) -> Color {
    match rarity {
        "Common" => Color::srgb(0.6, 0.6, 0.6),
        "Rare" => Color::srgb(1.0, 0.6, 0.0),
        "Epic" => Color::srgb(0.7, 0.3, 0.9),
        "Legendary" => Color::srgb(1.0, 0.84, 0.0),
        _ => Color::WHITE,
    }
}

fn load_shop_data(shop_channel: Res<ShopDataChannel>, shop_state: Res<ShopState>) {
    let sender = shop_channel.sender.clone();
    let filter = shop_state.current_filter.to_api_type();
    
    let rt = get_runtime();
    rt.spawn(async move {
        match network::fetch_cards_by_type(filter).await {
            Ok(cards) => {
                println!("[SHOP] {} cartes chargées", cards.len());
                sender.send(ShopDataEvent { cards }).ok();
            }
            Err(e) => {
                eprintln!("[SHOP] Erreur chargement: {}", e);
            }
        }
    });
}

fn poll_shop_data(
    shop_channel: Res<ShopDataChannel>,
    mut ev_data: EventWriter<ShopDataEvent>,
) {
    while let Ok(event) = shop_channel.receiver.try_recv() {
        ev_data.send(event);
    }
}

fn handle_shop_data_loaded(
    mut events: EventReader<ShopDataEvent>,
    mut shop_state: ResMut<ShopState>,
) {
    for event in events.read() {
        shop_state.cards = event.cards.clone();
        shop_state.is_loading = false;
        println!("[SHOP] {} cartes chargées et prêtes à afficher", shop_state.cards.len());
    }
}

fn rebuild_shop_ui_on_data_change(
    shop_state: Res<ShopState>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    query: Query<Entity, With<ShopScreen>>,
) {
    if shop_state.is_changed() && !shop_state.is_loading && !shop_state.cards.is_empty() {
        // Supprimer l'ancienne UI
        for entity in query.iter() {
            commands.entity(entity).despawn_recursive();
        }
        
        // Recréer l'UI avec les nouvelles données
        setup_shop_ui(commands, asset_server, shop_state);
    }
}

// ===================================
// HANDLERS
// ===================================

type FilterButtonQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Interaction, &'static CardFilter, &'static mut BackgroundColor),
    (Changed<Interaction>, With<Button>),
>;

fn handle_filter_buttons(
    mut interaction_query: FilterButtonQuery,
    mut shop_state: ResMut<ShopState>,
    shop_channel: Res<ShopDataChannel>,
) {
    for (interaction, filter, mut color) in &mut interaction_query {
        if *interaction == Interaction::Pressed && shop_state.current_filter != *filter {
            shop_state.current_filter = *filter;
            shop_state.is_loading = true;
            println!("[SHOP] Filtre changé: {:?}", filter);
            
            // Recharger les cartes avec le nouveau filtre
            let sender = shop_channel.sender.clone();
            let filter_type = filter.to_api_type();
            
            let rt = get_runtime();
            rt.spawn(async move {
                match network::fetch_cards_by_type(filter_type).await {
                    Ok(cards) => {
                        println!("[SHOP] {} cartes chargées", cards.len());
                        sender.send(ShopDataEvent { cards }).ok();
                    }
                    Err(e) => {
                        eprintln!("[SHOP] Erreur chargement: {}", e);
                    }
                }
            });
        }

        // Mise à jour visuelle
        if shop_state.current_filter == *filter {
            *color = BackgroundColor(BUTTON_ACTIVE);
        } else {
            *color = BackgroundColor(BUTTON_INACTIVE);
        }
    }
}

type BackButtonQuery<'w, 's> =
    Query<'w, 's, &'static Interaction, (Changed<Interaction>, With<BackButton>)>;

fn handle_back_button(
    mut interaction_query: BackButtonQuery,
    mut next_state: ResMut<NextState<super::AppState>>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            println!("[SHOP] Retour au menu");
            next_state.set(super::AppState::Home);
        }
    }
}

fn cleanup_shop_ui(mut commands: Commands, query: Query<Entity, With<ShopScreen>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
