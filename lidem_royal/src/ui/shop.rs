use bevy::prelude::*;
use bevy::input::mouse::MouseWheel;
use crate::client::network;
use crate::ui::components::navbar::spawn_navbar;
use crossbeam_channel::{unbounded, Receiver, Sender};
use std::sync::OnceLock;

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

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShopState>()
            .init_resource::<ShopDataChannel>()
            .init_resource::<ScrollTracking>() 
            .add_event::<ShopDataEvent>()
            .add_systems(OnEnter(super::AppState::Shop), (setup_shop_ui, load_shop_data))
            .add_systems(
                Update,
                (
                    handle_filter_buttons,
                    handle_refresh_button,
                    poll_shop_data,
                    handle_shop_data_loaded,
                    rebuild_shop_ui_on_data_change,
                    universal_scroll_system, // Système ajouté ici
                )
                    .run_if(in_state(super::AppState::Shop)),
            )
            .add_systems(OnExit(super::AppState::Shop), cleanup_shop_ui);
    }
}

const TEXT_WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
const TEXT_GOLD: Color = Color::srgb(1.0, 0.85, 0.35);
const BUTTON_ACTIVE: Color = Color::srgb(0.35, 0.65, 0.88);
const BUTTON_INACTIVE: Color = Color::srgb(0.25, 0.30, 0.40);

#[derive(Component)]
struct ShopScreen;

#[derive(Component)]
struct RefreshButton;

#[derive(Component, Default)]
struct ScrollingList {
    position: f32,
}

#[derive(Component)]
struct ScrollingListContent;

#[derive(Resource, Default)]
struct ScrollTracking {
    last_position: Option<Vec2>,
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum CardFilter { All, Troop, Building, Combattant }

#[derive(Resource)]
struct ShopState {
    current_filter: CardFilter,
    cards: Vec<network::Card>,
    is_loading: bool,
}

impl Default for ShopState {
    fn default() -> Self {
        Self { current_filter: CardFilter::All, cards: Vec::new(), is_loading: true }
    }
}

#[derive(Event)]
struct ShopDataEvent { cards: Vec<network::Card> }

#[derive(Resource)]
struct ShopDataChannel { sender: Sender<ShopDataEvent>, receiver: Receiver<ShopDataEvent> }

impl Default for ShopDataChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

impl CardFilter {
    fn to_api_type(&self) -> Option<String> {
        match self {
            CardFilter::All => None,
            CardFilter::Troop => Some("Troop".to_string()),
            CardFilter::Building => Some("Building".to_string()),
            CardFilter::Combattant => Some("Combattant".to_string()),
        }
    }
}

fn setup_shop_ui(mut commands: Commands, asset_server: Res<AssetServer>, shop_state: Res<ShopState>) {
    let font = asset_server.load("fonts/Bungee-Regular.ttf");
    let background_image = asset_server.load("ui/boutique_page/boutique_background.png");

    commands.spawn((Camera2d, ShopScreen));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            ShopScreen,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                ImageNode::new(background_image),
                ZIndex(-1),
            ));
            
            root.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Percent(83.0),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|parent| {
                // Titre "BOUTIQUE" - Image centrée
                parent.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(120.0),
                        flex_shrink: 0.0,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|header| {
                    header.spawn((
                        ImageNode::new(asset_server.load("ui/boutique_page/boutique_icon.png")),
                        Node {
                            width: Val::Px(300.0),
                            aspect_ratio: Some(3.75), // Ratio largeur/hauteur approximatif (ajustez selon votre image)
                            ..default()
                        },
                    ));
                });

                // Filtres
                parent.spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(80.0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    padding: UiRect::all(Val::Px(10.0)),
                    ..default()
                })
                .with_children(|parent| {
                    spawn_filter_button(parent, "Tout", CardFilter::All, font.clone(), shop_state.current_filter);
                    spawn_filter_button(parent, "Troupe", CardFilter::Troop, font.clone(), shop_state.current_filter);
                    spawn_filter_button(parent, "Bâtiment", CardFilter::Building, font.clone(), shop_state.current_filter);
                    spawn_filter_button(parent, "Combattant", CardFilter::Combattant, font.clone(), shop_state.current_filter);
                    
                    // Bouton Refresh
                    parent
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(60.0),
                                height: Val::Px(60.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.35, 0.85, 0.45, 0.8)),
                            BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
                            BorderRadius::all(Val::Px(15.0)),
                            RefreshButton,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("🔄"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 26.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                            ));
                        });
                });

                // --- ZONE DE SCROLL ---
                parent.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        overflow: Overflow::clip(),
                        padding: UiRect {
                            left: Val::Px(30.0),
                            right: Val::Px(30.0),
                            top: Val::Px(10.0),
                            bottom: Val::Px(20.0),
                        },
                        ..default()
                    },
                    ScrollingList::default(),
                ))
                .with_children(|window| {
                    window.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                        ScrollingListContent,
                    ))
                    .with_children(|content| {
                        if shop_state.is_loading {
                            content.spawn((
                                Text::new("Chargement des cartes..."),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                            ));
                        } else {
                            content.spawn((
                                Text::new("⭐ Cartes disponibles"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 24.0,
                                    ..default()
                                },
                                TextColor(TEXT_GOLD),
                                Node {
                                    margin: UiRect::bottom(Val::Px(20.0)),
                                    ..default()
                                },
                            ));
                            
                            content.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::Center,
                                row_gap: Val::Px(25.0),
                                column_gap: Val::Px(25.0),
                                padding: UiRect::bottom(Val::Px(30.0)),
                                ..default()
                            })
                            .with_children(|grid| {
                                for card in &shop_state.cards {
                                    spawn_card_item(grid, card, &asset_server, font.clone());
                                }
                            });
                        }
                    });
                });
            });
            spawn_navbar(root, &asset_server);
        });
}

fn universal_scroll_system(
    mut mouse_wheel_events: EventReader<MouseWheel>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut cursor_evr: EventReader<CursorMoved>,
    mut scroll_tracking: ResMut<ScrollTracking>,
    mut query_list: Query<(&mut ScrollingList, &Children)>,
    mut query_content: Query<&mut Node, (With<ScrollingListContent>, Without<ScrollingList>)>,
) {
    let mut scroll_delta = 0.0;

    for event in mouse_wheel_events.read() {
        scroll_delta += event.y * 1.0; // Scroll plus lent
    }

    let mut current_pos = None;
    if let Some(cursor) = cursor_evr.read().last() { current_pos = Some(cursor.position); }
    if let Some(touch) = touches.first_pressed_position() { current_pos = Some(touch); }

    // Vérifier si on est en train de faire un drag (souris ou tactile)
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
        for (mut scrolling_list, children) in &mut query_list {
            scrolling_list.position += scroll_delta;
            scrolling_list.position = scrolling_list.position.min(0.0); // Bloque en haut

            for &child in children.iter() {
                if let Ok(mut content_node) = query_content.get_mut(child) {
                    content_node.top = Val::Px(scrolling_list.position);
                }
            }
        }
    }
}

// Les fonctions helper (spawn_filter_button, spawn_card_item, etc.) 
// restent identiques à ta version précédente.
// ... (Copier-coller le reste du fichier ici)

fn spawn_filter_button(parent: &mut ChildBuilder, label: &str, filter: CardFilter, font: Handle<Font>, current_filter: CardFilter) {
    let is_active = filter == current_filter;
    parent.spawn((
        Button,
        Node {
            width: Val::Px(155.0),
            height: Val::Px(60.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(if is_active { BUTTON_ACTIVE } else { BUTTON_INACTIVE }),
        BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
        BorderRadius::all(Val::Px(15.0)),
        filter,
    ))
    .with_children(|parent| {
        parent.spawn((
            Text::new(label),
            TextFont {
                font,
                font_size: 18.0,
                ..default()
            },
            TextColor(TEXT_WHITE),
        ));
    });
}

fn spawn_card_item(parent: &mut ChildBuilder, card: &network::Card, asset_server: &AssetServer, font: Handle<Font>) {
    let gold_cost = match card.rarity.as_str() {
        "Common" => 100, "Rare" => 250, "Epic" => 500, "Legendary" => 1000, _ => 200,
    };
    
    parent.spawn((
        Node {
            width: Val::Percent(30.0),
            min_width: Val::Px(250.0),
            max_width: Val::Px(380.0),
            height: Val::Px(520.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(15.0)),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.20, 0.24, 0.32, 0.92)),
        BorderColor(Color::srgba(0.45, 0.52, 0.68, 0.8)),
        BorderRadius::all(Val::Px(18.0)),
    ))
    .with_children(|parent| {
        // Image de la carte
        let icon_path = card.icon_path.clone().unwrap_or_else(|| "ui/logo.png".to_string());
        parent.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(320.0),
                margin: UiRect::bottom(Val::Px(10.0)),
                ..default()
            },
            ImageNode::new(asset_server.load(&icon_path)),
        ));

        // Nom de la carte (centré et plus visible)
        parent.spawn((
            Text::new(&card.label),
            TextFont {
                font: font.clone(),
                font_size: 18.0,
                ..default()
            },
            TextColor(TEXT_WHITE),
            Node {
                margin: UiRect::bottom(Val::Px(10.0)),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ));

        // Stats compactes en une ligne
        parent
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceAround,
                margin: UiRect::bottom(Val::Px(10.0)),
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|parent| {
                // Rareté
                parent.spawn((
                    Text::new(&card.rarity),
                    TextFont {
                        font: font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(get_rarity_color(&card.rarity)),
                ));
                
                // Coût en élixir
                parent.spawn((
                    Text::new(format!("⚡{}", card.elixir_cost)),
                    TextFont {
                        font: font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.8, 0.4, 0.9)),
                ));
            });

        // Stats détaillées en 2 colonnes
        parent
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceAround,
                margin: UiRect::bottom(Val::Px(15.0)),
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|parent| {
                if let Some(health) = card.health {
                    parent.spawn((
                        Text::new(format!("❤️ {}", health)),
                        TextFont {
                            font: font.clone(),
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.4, 0.4)),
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
                    ));
                }
            });

        // Bouton d'achat
        parent
            .spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(55.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(3.0)),
                    margin: UiRect::top(Val::Auto),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.35, 0.65, 0.88, 0.95)),
                BorderColor(Color::srgba(1.0, 0.85, 0.35, 1.0)),
                BorderRadius::all(Val::Px(12.0)),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Text::new(format!("ACHETER\n {} COOKS", gold_cost)),
                    TextFont {
                        font: font.clone(),
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(TEXT_GOLD),
                    TextLayout {
                        justify: JustifyText::Center,
                        ..default()
                    },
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
        if let Ok(cards) = network::fetch_cards_by_type(filter).await {
            sender.send(ShopDataEvent { cards }).ok();
        }
    });
}

fn poll_shop_data(shop_channel: Res<ShopDataChannel>, mut ev_data: EventWriter<ShopDataEvent>) {
    while let Ok(event) = shop_channel.receiver.try_recv() { ev_data.send(event); }
}

fn handle_shop_data_loaded(mut events: EventReader<ShopDataEvent>, mut shop_state: ResMut<ShopState>) {
    for event in events.read() {
        shop_state.cards = event.cards.clone();
        shop_state.is_loading = false;
    }
}

fn rebuild_shop_ui_on_data_change(shop_state: Res<ShopState>, mut commands: Commands, asset_server: Res<AssetServer>, query: Query<Entity, With<ShopScreen>>) {
    if shop_state.is_changed() && !shop_state.is_loading {
        for e in query.iter() { commands.entity(e).despawn_recursive(); }
        setup_shop_ui(commands, asset_server, shop_state);
    }
}

fn handle_filter_buttons(
    mut q: Query<(&Interaction, &CardFilter, &mut BackgroundColor), (Changed<Interaction>, With<Button>)>,
    mut state: ResMut<ShopState>,
    shop_channel: Res<ShopDataChannel>,
) {
    for (int, filter, mut col) in &mut q {
        if *int == Interaction::Pressed && state.current_filter != *filter {
            state.current_filter = *filter;
            state.is_loading = true;
            
            // Recharger les cartes avec le nouveau filtre
            let sender = shop_channel.sender.clone();
            let filter_type = filter.to_api_type();
            
            let rt = get_runtime();
            rt.spawn(async move {
                if let Ok(cards) = network::fetch_cards_by_type(filter_type).await {
                    sender.send(ShopDataEvent { cards }).ok();
                }
            });
        }
        *col = if state.current_filter == *filter { BackgroundColor(BUTTON_ACTIVE) } else { BackgroundColor(BUTTON_INACTIVE) };
    }
}

fn handle_refresh_button(
    q: Query<&Interaction, (Changed<Interaction>, With<RefreshButton>)>,
    mut state: ResMut<ShopState>,
    shop_channel: Res<ShopDataChannel>,
) {
    for int in &q {
        if *int == Interaction::Pressed {
            state.is_loading = true;
            
            let sender = shop_channel.sender.clone();
            let filter = state.current_filter.to_api_type();
            
            let rt = get_runtime();
            rt.spawn(async move {
                if let Ok(cards) = network::fetch_cards_by_type(filter).await {
                    sender.send(ShopDataEvent { cards }).ok();
                }
            });
        }
    }
}

fn cleanup_shop_ui(mut commands: Commands, query: Query<Entity, With<ShopScreen>>) {
    for e in query.iter() { commands.entity(e).despawn_recursive(); }
}