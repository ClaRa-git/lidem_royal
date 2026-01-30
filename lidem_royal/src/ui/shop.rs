use bevy::prelude::*;
use bevy::ui::ComputedNode;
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
            .init_resource::<HorizontalScrollTracking>()
            .init_resource::<CooksResource>()
            .init_resource::<PromoCodeState>()
            .init_resource::<PromoCodeCursorTimer>()
            .init_resource::<BuyCooksPurchaseFlow>()
            .init_resource::<BuyCardChannel>()
            .add_event::<ShopDataEvent>()
            .add_systems(Startup, load_cooks_from_database)
            .add_systems(OnEnter(super::AppState::Shop), (setup_shop_ui, load_shop_data))
            .add_systems(
                Update,
                (
                    handle_filter_buttons,
                    handle_refresh_button,
                    handle_buy_cooks_button,
                    handle_buy_cooks_popup,
                    buy_cooks_purchase_flow_system,
                    handle_buy_card_button,
                    handle_promo_code_focus,
                    poll_buy_card_result,
                    handle_promo_code_input,
                    update_promo_input_visual_state,
                    update_promo_cursor_blink,
                )
                    .run_if(in_state(super::AppState::Shop)),
            )
            .add_systems(
                Update,
                (
                    handle_promo_code_button,
                    poll_shop_data,
                    handle_shop_data_loaded,
                    rebuild_shop_ui_on_data_change,
                    universal_scroll_system,
                    horizontal_scroll_system,
                    handle_shop_resize,
                    generate_cooks_over_time,
                    update_cooks_display,
                    save_cooks_to_database,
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
const PROMO_BG: Color = Color::srgba(0.08, 0.10, 0.14, 0.92);
const PROMO_INPUT_BG: Color = Color::srgba(0.15, 0.15, 0.2, 0.95);
const PROMO_INPUT_BG_FOCUS: Color = Color::srgba(0.20, 0.22, 0.30, 0.98);
const PROMO_INPUT_BORDER: Color = Color::srgba(0.4, 0.4, 0.5, 0.9);
const PROMO_INPUT_BORDER_FOCUS: Color = Color::srgba(0.6, 0.8, 1.0, 1.0);
/// Vitesse du scroll tactile / drag (0.5 = moitié moins rapide, 1.0 = vitesse normale)
const TOUCH_SCROLL_SPEED: f32 = 0.5;
/// Vitesse du scroll molette / pavé tactile (réduire pour ralentir)
const WHEEL_SCROLL_SPEED: f32 = 12.0;
/// Durée du loader avant affichage de la validation (secondes)
const LOADER_DURATION: f32 = 1.5;
/// Durée d'affichage de la popup de validation avant fermeture (secondes)
const VALIDATION_POPUP_DURATION: f32 = 3.0;

#[derive(Component)]
struct ShopScreen;

#[derive(Component)]
struct RefreshButton;

#[derive(Component)]
struct CooksDisplay;

#[derive(Component)]
struct CooksAvailableDisplay;

#[derive(Component)]
struct ClaimCooksButton;

#[derive(Component)]
struct PromoCodeInput;

#[derive(Component)]
struct PromoCodeInputText;

#[derive(Component)]
struct PromoCodeCursor;

#[derive(Component)]
struct PromoCodeButton;

#[derive(Component)]
struct BuyCardButton {
    card_id: Option<i64>,
    cost: u32,
}

#[derive(Component)]
struct BuyCooksButton;

#[derive(Component)]
struct BuyCooksPopup;

#[derive(Component)]
struct BuyCooksCloseButton;

#[derive(Component)]
struct BuyCooksAmountButton(pub u32);

#[derive(Component)]
struct ShopRoot;

#[derive(Component)]
struct BuyCooksLoader;

#[derive(Component)]
struct BuyCooksValidationPopup;

#[derive(Resource, Default)]
struct BuyCooksPurchaseFlow {
    phase: Option<PurchasePhase>,
}

#[derive(Resource)]
struct BuyCardChannel {
    sender: Sender<BuyCardResult>,
    receiver: Receiver<BuyCardResult>,
}

impl Default for BuyCardChannel {
    fn default() -> Self {
        let (sender, receiver) = unbounded();
        Self { sender, receiver }
    }
}

struct BuyCardResult {
    success: bool,
    card_id: i64,
    cost: u32,
    error: Option<String>,
}

enum PurchasePhase {
    Loading { amount: u32, timer: Timer },
    Validation { timer: Timer },
}

#[derive(Component, Default)]
struct ScrollingList {
    position: f32,
}

#[derive(Component)]
struct ScrollingListContent;

#[derive(Component, Default)]
struct HorizontalScrollingList {
    position: f32,
}

#[derive(Component)]
struct HorizontalScrollingListContent;

#[derive(Resource, Default)]
struct ScrollTracking {
    last_position: Option<Vec2>,
}

#[derive(Resource, Default)]
struct HorizontalScrollTracking {
    last_position: Option<Vec2>,
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum CardFilter { All, Troop, Building }

#[derive(Resource)]
struct ShopState {
    current_filter: CardFilter,
    cards: Vec<network::Card>,
    is_loading: bool,
}

#[derive(Resource, Default)]
struct PromoCodeState {
    input: String,
    focused: bool,
}

#[derive(Resource)]
struct PromoCodeCursorTimer {
    timer: Timer,
    visible: bool,
}

impl Default for PromoCodeCursorTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.5, TimerMode::Repeating),
            visible: true,
        }
    }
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

#[derive(Resource)]
pub struct CooksResource {
    pub available: u32,
    pub owned: u32,
    timer: Timer,
    last_saved_owned: Option<u32>,
}

impl Default for CooksResource {
    fn default() -> Self {
        Self {
            available: 0,
            owned: 100,
            timer: Timer::from_seconds(60.0, TimerMode::Repeating),
            last_saved_owned: None,
        }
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
        }
    }
}

// Charger les cooks depuis la base de données
fn load_cooks_from_database(mut cooks: ResMut<CooksResource>) {
    if let Some(token) = crate::client::session::load_token() {
        let rt = get_runtime();
        rt.block_on(async {
            match network::get_user_cooks(token).await {
                Ok(user_cooks) => {
                    cooks.owned = user_cooks;
                    cooks.last_saved_owned = Some(user_cooks);
                }
                Err(e) => {
                    println!("❌ Erreur lors du chargement des cooks: {}", e);
                }
            }
        });
    }
}

// Sauvegarder les cooks dans la base de données uniquement quand `owned` change réellement
fn save_cooks_to_database(mut cooks: ResMut<CooksResource>) {
    let owned = cooks.owned;
    // Ne sauvegarder que si on a déjà chargé depuis la BDD et que owned a changé
    let should_save = cooks.last_saved_owned.is_some() && cooks.last_saved_owned != Some(owned);

    if should_save {
        if let Some(token) = crate::client::session::load_token() {
            cooks.last_saved_owned = Some(owned);
            let rt = get_runtime();
            rt.spawn(async move {
                match network::update_user_cooks(token, owned).await {
                    Ok(_) => {
                    }
                    Err(e) => {
                        println!("❌ Erreur lors de la sauvegarde des cooks: {}", e);
                    }
                }
            });
        }
    }
}

fn generate_cooks_over_time(time: Res<Time>, mut cooks: ResMut<CooksResource>) {
    cooks.timer.tick(time.delta());

    if cooks.timer.just_finished() {
        cooks.available += 1;
    }
}

fn update_cooks_display(
    cooks: Res<CooksResource>,
    promo_state: Res<PromoCodeState>,
    mut owned_query: Query<&mut Text, With<CooksDisplay>>,
    mut available_query: Query<&mut Text, (With<CooksAvailableDisplay>, Without<CooksDisplay>)>,
    mut promo_query: Query<(&mut Text, &mut TextColor), (With<PromoCodeInputText>, Without<CooksDisplay>, Without<CooksAvailableDisplay>)>,
) {
    if cooks.is_changed() {
        for mut text in &mut owned_query {
            **text = format!("{}", cooks.owned);
        }

        for mut text in &mut available_query {
            **text = format!("{}", cooks.available);
        }
    }

    if promo_state.is_changed() {
        for (mut text, mut color) in &mut promo_query {
            if promo_state.input.is_empty() {
                if promo_state.focused {
                    **text = "".to_string();
                    *color = TextColor(TEXT_WHITE);
                } else {
                    **text = "Clique ici et tape...".to_string();
                    *color = TextColor(Color::srgb(0.5, 0.5, 0.5));
                }
            } else {
                **text = promo_state.input.clone();
                *color = TextColor(TEXT_WHITE);
            }
        }
    }
}

fn handle_buy_cooks_button(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<BuyCooksButton>)>,
    root_query: Query<Entity, With<ShopRoot>>,
    popup_query: Query<Entity, With<BuyCooksPopup>>,
    purchase_flow: Res<BuyCooksPurchaseFlow>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    for interaction in &mut interaction_query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if popup_query.iter().next().is_some() {
            return;
        }
        // Bloquer pendant le loader et la popup de validation
        if purchase_flow.phase.is_some() {
            return;
        }
        let Ok(root) = root_query.get_single() else { return };
        let font = asset_server.load("fonts/Bungee-Regular.ttf");
        let cooks_image = asset_server.load("images/icons/cooks.png");

        commands.entity(root).with_children(|parent| {
            parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                ZIndex(100),
                BuyCooksPopup,
            ))
            .with_children(|popup| {
                popup.spawn((
                    Node {
                        width: Val::Px(320.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(24.0)),
                        row_gap: Val::Px(16.0),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.18, 0.22)),
                    BorderRadius::all(Val::Px(16.0)),
                    BorderColor(Color::srgba(1.0, 0.85, 0.35, 0.8)),
                ))
                .with_children(|panel| {
                    panel.spawn((
                        Text::new("Acheter des Cooks"),
                        TextFont { font: font.clone(), font_size: 22.0, ..default() },
                        TextColor(TEXT_GOLD),
                    ));

                    for (amount, price) in [(100, "0.99€"), (500, "3.99€"), (1000, "6.99€")] {
                        panel.spawn((
                            Button,
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(50.0),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(16.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.2, 0.7, 0.3, 0.9)),
                            BorderRadius::all(Val::Px(10.0)),
                            BuyCooksAmountButton(amount),
                        ))
                        .with_children(|btn| {
                            btn.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            }).with_children(|row| {
                                row.spawn((
                                    Node { width: Val::Px(24.0), height: Val::Px(24.0), ..default() },
                                    ImageNode::new(cooks_image.clone()),
                                ));
                                row.spawn((
                                    Text::new(format!("{} Cooks", amount)),
                                    TextFont { font: font.clone(), font_size: 16.0, ..default() },
                                    TextColor(TEXT_WHITE),
                                ));
                            });
                            btn.spawn((
                                Text::new(price),
                                TextFont { font: font.clone(), font_size: 16.0, ..default() },
                                TextColor(TEXT_WHITE),
                            ));
                        });
                    }

                    panel.spawn((
                        Button,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(44.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.35, 0.35, 0.4)),
                        BorderRadius::all(Val::Px(10.0)),
                        BuyCooksCloseButton,
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("Fermer"),
                            TextFont { font: font.clone(), font_size: 16.0, ..default() },
                            TextColor(TEXT_WHITE),
                        ));
                    });
                });
            });
        });
    }
}

fn handle_buy_cooks_popup(
    mut interaction_query: Query<
        (&Interaction, Option<&BuyCooksAmountButton>, Option<&BuyCooksCloseButton>),
        (Changed<Interaction>, With<Button>, Or<(With<BuyCooksAmountButton>, With<BuyCooksCloseButton>)>),
    >,
    mut commands: Commands,
    mut purchase_flow: ResMut<BuyCooksPurchaseFlow>,
    popup_query: Query<Entity, With<BuyCooksPopup>>,
    root_query: Query<Entity, With<ShopRoot>>,
    asset_server: Res<AssetServer>,
) {
    for (interaction, amount_btn, close_btn) in &mut interaction_query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if let Some(amount_btn) = amount_btn {
            // Fermer la popup d'achat
            for entity in &popup_query {
                commands.entity(entity).despawn_recursive();
            }
            // Lancer le flux : loader -> validation
            purchase_flow.phase = Some(PurchasePhase::Loading {
                amount: amount_btn.0,
                timer: Timer::from_seconds(LOADER_DURATION, TimerMode::Once),
            });
            // Spawn le loader
            let Ok(root) = root_query.get_single() else { return };
            let font = asset_server.load("fonts/Bungee-Regular.ttf");
            spawn_buy_cooks_loader(&mut commands, root, font);
            return;
        }
        if close_btn.is_some() {
            for entity in &popup_query {
                commands.entity(entity).despawn_recursive();
            }
            return;
        }
    }
}

fn spawn_buy_cooks_loader(commands: &mut Commands, root: Entity, font: Handle<Font>) {
    commands.entity(root).with_children(|parent| {
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
            ZIndex(110),
            BuyCooksLoader,
        ))
        .with_children(|loader| {
            loader.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(20.0),
                    padding: UiRect::all(Val::Px(40.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.15, 0.18)),
                BorderRadius::all(Val::Px(16.0)),
                BorderColor(Color::srgba(1.0, 0.85, 0.35, 0.6)),
            ))
            .with_children(|panel| {
                // Spinner simplifié : petit carré qui pulse
                panel.spawn((
                    Node {
                        width: Val::Px(40.0),
                        height: Val::Px(40.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1.0, 0.85, 0.35, 0.8)),
                    BorderRadius::all(Val::Px(8.0)),
                ));
                panel.spawn((
                    Text::new("Chargement..."),
                    TextFont { font, font_size: 18.0, ..default() },
                    TextColor(TEXT_GOLD),
                ));
            });
        });
    });
}

fn spawn_buy_cooks_validation_popup(
    commands: &mut Commands,
    root: Entity,
    font: Handle<Font>,
    amount: u32,
    cooks_image: Handle<Image>,
) {
    commands.entity(root).with_children(|parent| {
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            ZIndex(105),
            BuyCooksValidationPopup,
        ))
        .with_children(|overlay| {
            overlay.spawn((
                Node {
                    width: Val::Px(280.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(28.0)),
                    row_gap: Val::Px(20.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.15, 0.18, 0.22)),
                BorderRadius::all(Val::Px(16.0)),
                BorderColor(Color::srgba(0.2, 0.8, 0.35, 0.9)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("Achat réussi !"),
                    TextFont { font: font.clone(), font_size: 22.0, ..default() },
                    TextColor(Color::srgb(0.2, 0.9, 0.4)),
                ));
                panel.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                }).with_children(|row| {
                    row.spawn((
                        Node { width: Val::Px(32.0), height: Val::Px(32.0), ..default() },
                        ImageNode::new(cooks_image),
                    ));
                    row.spawn((
                        Text::new(format!("+{} Cooks", amount)),
                        TextFont { font: font.clone(), font_size: 20.0, ..default() },
                        TextColor(TEXT_WHITE),
                    ));
                });
                panel.spawn((
                    Text::new("Cette fenêtre se ferme automatiquement..."),
                    TextFont { font, font_size: 12.0, ..default() },
                    TextColor(Color::srgb(0.6, 0.6, 0.65)),
                ));
            });
        });
    });
}

fn buy_cooks_purchase_flow_system(
    time: Res<Time>,
    mut commands: Commands,
    mut purchase_flow: ResMut<BuyCooksPurchaseFlow>,
    mut cooks: ResMut<CooksResource>,
    root_query: Query<Entity, With<ShopRoot>>,
    loader_query: Query<Entity, With<BuyCooksLoader>>,
    validation_query: Query<Entity, With<BuyCooksValidationPopup>>,
    asset_server: Res<AssetServer>,
) {
    let Some(phase) = &mut purchase_flow.phase else { return };

    match phase {
        PurchasePhase::Loading { amount, timer } => {
            timer.tick(time.delta());
            if timer.finished() {
                // Ajouter les cooks
                cooks.owned += *amount;
                // Sauvegarder immédiatement en BDD de manière synchrone pour éviter les problèmes de synchronisation
                if let Some(token) = crate::client::session::load_token() {
                    let owned = cooks.owned;
                    cooks.last_saved_owned = Some(owned);
                    let rt = get_runtime();
                    rt.block_on(async {
                        if let Err(e) = network::update_user_cooks(token, owned).await {
                            println!("❌ Erreur lors de la sauvegarde des cooks: {}", e);
                        }
                    });
                }
                // Despawn le loader
                for entity in &loader_query {
                    commands.entity(entity).despawn_recursive();
                }
                // Spawn la popup de validation
                let Ok(root) = root_query.get_single() else {
                    purchase_flow.phase = None;
                    return;
                };
                let font = asset_server.load("fonts/Bungee-Regular.ttf");
                let cooks_image = asset_server.load("images/icons/cooks.png");
                spawn_buy_cooks_validation_popup(&mut commands, root, font, *amount, cooks_image);
                // Passer en phase validation
                *phase = PurchasePhase::Validation {
                    timer: Timer::from_seconds(VALIDATION_POPUP_DURATION, TimerMode::Once),
                };
            }
        }
        PurchasePhase::Validation { timer } => {
            timer.tick(time.delta());
            if timer.finished() {
                for entity in &validation_query {
                    commands.entity(entity).despawn_recursive();
                }
                purchase_flow.phase = None;
            }
        }
    }
}

fn handle_buy_card_button(
    mut interaction_query: Query<(&Interaction, &BuyCardButton, &mut BackgroundColor), (Changed<Interaction>, With<Button>)>,
    buy_card_channel: Res<BuyCardChannel>,
    cooks: Res<CooksResource>,
    purchase_flow: Res<BuyCooksPurchaseFlow>,
    popup_query: Query<Entity, With<BuyCooksPopup>>,
) {
    for (interaction, buy_button, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                // Bloquer tant que la popup d'achat cooks (loader ou validation) est affichée
                if purchase_flow.phase.is_some() || popup_query.iter().next().is_some() {
                    *color = BackgroundColor(Color::srgba(0.25, 0.55, 0.78, 0.95));
                    continue;
                }
                if cooks.owned < buy_button.cost {
                    println!("❌ Pas assez de cooks! Besoin: {}, Possédé: {}", buy_button.cost, cooks.owned);
                    *color = BackgroundColor(Color::srgba(0.25, 0.55, 0.78, 0.95));
                    continue;
                }
                if let Some(card_id) = buy_button.card_id {
                    if crate::client::session::load_token().is_none() {
                        println!("❌ Connectez-vous pour acheter une carte");
                        *color = BackgroundColor(Color::srgba(0.25, 0.55, 0.78, 0.95));
                        continue;
                    }
                    let token = crate::client::session::load_token().unwrap();
                    let cost = buy_button.cost;
                    let sender = buy_card_channel.sender.clone();
                    let rt = get_runtime();
                    rt.spawn(async move {
                        let result = match network::buy_card(&token, card_id, cost).await {
                            Ok(()) => BuyCardResult {
                                success: true,
                                card_id,
                                cost,
                                error: None,
                            },
                            Err(e) => BuyCardResult {
                                success: false,
                                card_id,
                                cost,
                                error: Some(e),
                            },
                        };
                        let _ = sender.send(result);
                    });
                }
                *color = BackgroundColor(Color::srgba(0.25, 0.55, 0.78, 0.95));
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgba(0.45, 0.75, 0.98, 0.95));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgba(0.35, 0.65, 0.88, 0.95));
            }
        }
    }
}

fn poll_buy_card_result(
    buy_card_channel: Res<BuyCardChannel>,
    mut cooks: ResMut<CooksResource>,
) {
    while let Ok(result) = buy_card_channel.receiver.try_recv() {
        if result.success {
            cooks.owned = cooks.owned.saturating_sub(result.cost);
            println!("✅ Carte achetée! Reste: {} cooks. La carte est débloquée dans votre collection.", cooks.owned);
        } else {
            println!("❌ Achat échoué: {}", result.error.unwrap_or_default());
        }
    }
}

// Système pour gérer la saisie du code promo
fn handle_promo_code_focus(
    mouse_button: Res<ButtonInput<MouseButton>>,
    interaction_query: Query<&Interaction, With<PromoCodeInput>>,
    mut promo_state: ResMut<PromoCodeState>,
) {
    let is_pressed = interaction_query
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed);
    let is_hovered_or_pressed = interaction_query
        .iter()
        .any(|interaction| *interaction != Interaction::None);

    if is_pressed {
        promo_state.focused = true;
        return;
    }

    if mouse_button.just_pressed(MouseButton::Left) && !is_hovered_or_pressed {
        promo_state.focused = false;
    }
}

fn handle_promo_code_input(
    mut key_events: EventReader<bevy::input::keyboard::KeyboardInput>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut promo_state: ResMut<PromoCodeState>,
    mut cooks: ResMut<CooksResource>,
) {
    if !promo_state.focused {
        return;
    }

    if keyboard.just_pressed(KeyCode::Backspace) {
        promo_state.input.pop();
    }
    if keyboard.just_pressed(KeyCode::Enter) {
        apply_promo_code(&mut promo_state, &mut cooks);
        return;
    }

    for event in key_events.read() {
        use bevy::input::{keyboard::Key, ButtonState};
        if event.state != ButtonState::Pressed {
            continue;
        }
        if let Key::Character(ref s) = event.logical_key {
            for c in s.chars() {
                if !c.is_control() && promo_state.input.len() < 20 {
                    promo_state.input.push(c);
                }
            }
        }
    }
}

fn apply_promo_code(promo_state: &mut PromoCodeState, cooks: &mut CooksResource) {
    let added = if promo_state.input.to_lowercase() == "blangéro" ||
       promo_state.input.to_lowercase() == "blangero" {
        cooks.owned += 5000;
        promo_state.input.clear();
        true
    } else if promo_state.input.to_lowercase() == "iamrich" {
        cooks.owned += 10000;
        promo_state.input.clear();
        true
    } else {
        println!("❌ Code promo invalide: {}", promo_state.input);
        false
    };

    // Sauvegarder immédiatement en BDD de manière synchrone
    if added {
        if let Some(token) = crate::client::session::load_token() {
            let owned = cooks.owned;
            cooks.last_saved_owned = Some(owned);
            let rt = get_runtime();
            rt.block_on(async {
                if let Err(e) = network::update_user_cooks(token, owned).await {
                    println!("❌ Erreur lors de la sauvegarde des cooks: {}", e);
                }
            });
        }
    }
}

fn update_promo_input_visual_state(
    promo_state: Res<PromoCodeState>,
    mut input_query: Query<(&mut BackgroundColor, &mut BorderColor), With<PromoCodeInput>>,
) {
    if !promo_state.is_changed() {
        return;
    }

    for (mut bg, mut border) in &mut input_query {
        if promo_state.focused {
            *bg = BackgroundColor(PROMO_INPUT_BG_FOCUS);
            *border = BorderColor(PROMO_INPUT_BORDER_FOCUS);
        } else {
            *bg = BackgroundColor(PROMO_INPUT_BG);
            *border = BorderColor(PROMO_INPUT_BORDER);
        }
    }
}

fn update_promo_cursor_blink(
    time: Res<Time>,
    promo_state: Res<PromoCodeState>,
    mut cursor_timer: ResMut<PromoCodeCursorTimer>,
    mut cursor_query: Query<&mut Visibility, With<PromoCodeCursor>>,
) {
    cursor_timer.timer.tick(time.delta());

    if cursor_timer.timer.just_finished() {
        cursor_timer.visible = !cursor_timer.visible;
    }

    for mut visibility in &mut cursor_query {
        if promo_state.focused && cursor_timer.visible {
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

// Système pour valider le code promo
fn handle_promo_code_button(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<PromoCodeButton>)>,
    mut cooks: ResMut<CooksResource>,
    mut promo_state: ResMut<PromoCodeState>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                let added = if promo_state.input.to_lowercase() == "blangéro" ||
                   promo_state.input.to_lowercase() == "blangero" {
                    cooks.owned += 5000;
                    promo_state.input.clear();
                    true
                } else if promo_state.input.to_lowercase() == "iamrich" {
                    cooks.owned += 10000;
                    promo_state.input.clear();
                    true
                } else {
                    println!("❌ Code promo invalide: {}", promo_state.input);
                    false
                };
                // Sauvegarder immédiatement en BDD de manière synchrone
                if added {
                    if let Some(token) = crate::client::session::load_token() {
                        let owned = cooks.owned;
                        cooks.last_saved_owned = Some(owned);
                        let rt = get_runtime();
                        rt.block_on(async {
                            if let Err(e) = network::update_user_cooks(token, owned).await {
                                println!("❌ Erreur lors de la sauvegarde des cooks: {}", e);
                            }
                        });
                    }
                }
                *color = BackgroundColor(Color::srgba(0.8, 0.6, 0.2, 0.95));
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgba(1.0, 0.9, 0.4, 0.95));
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgba(0.9, 0.7, 0.3, 0.95));
            }
        }
    }
}

fn setup_shop_ui(mut commands: Commands, asset_server: Res<AssetServer>, shop_state: Res<ShopState>, cooks: Res<CooksResource>, promo_state: Res<PromoCodeState>) {
    let font = asset_server.load("fonts/Bungee-Regular.ttf");
    let background_image = asset_server.load("ui/boutique_page/boutique_background.png");
    let cooks_image = asset_server.load("images/icons/cooks.png");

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
            ShopRoot,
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
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                padding: UiRect::horizontal(Val::Px(20.0)),
                ..default()
            })
            .with_children(|parent| {
                // Header avec background + icône BOUTIQUE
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
                        ImageNode::new(asset_server.load("ui/header/header_background.png")),
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        ZIndex(-1),
                    ));
                    header.spawn((
                        ImageNode::new(asset_server.load("ui/boutique_page/boutique_icon.png")),
                        Node {
                            width: Val::Px(280.0),
                            aspect_ratio: Some(3.75),
                            ..default()
                        },
                    ));
                });

                // Barre de filtres avec cooks à droite (scroll horizontal)
                parent.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(80.0),
                        flex_shrink: 0.0,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    HorizontalScrollingList::default(),
                ))
                .with_children(|scroll| {
                    scroll.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(12.0),
                            padding: UiRect::all(Val::Px(10.0)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        HorizontalScrollingListContent,
                    ))
                    .with_children(|parent| {
                    spawn_filter_button(parent, "Tout", CardFilter::All, font.clone(), shop_state.current_filter);
                    spawn_filter_button(parent, "Troupe", CardFilter::Troop, font.clone(), shop_state.current_filter);
                    spawn_filter_button(parent, "Bâtiment", CardFilter::Building, font.clone(), shop_state.current_filter);
                    
                    // Rectangle vert avec cooks + bouton +
                    parent.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    }).with_children(|cooks_row| {
                        cooks_row.spawn((
                            Node {
                                width: Val::Px(160.0),
                                height: Val::Px(60.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.2, 0.7, 0.3, 0.9)),
                            BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
                            BorderRadius::all(Val::Px(15.0)),
                        ))
                        .with_children(|cooks_box| {
                            cooks_box.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            }).with_children(|row| {
                                row.spawn((
                                    Node {
                                        width: Val::Px(28.0),
                                        height: Val::Px(28.0),
                                        ..default()
                                    },
                                    ImageNode::new(cooks_image.clone()),
                                ));

                                row.spawn((
                                    Text::new(format!("{}", cooks.owned)),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 24.0,
                                        ..default()
                                    },
                                    TextColor(TEXT_WHITE),
                                    CooksDisplay,
                                ));
                            });
                        });

                        cooks_row.spawn((
                            Button,
                            Node {
                                width: Val::Px(44.0),
                                height: Val::Px(44.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.2, 0.7, 0.3, 0.95)),
                            BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
                            BorderRadius::all(Val::Px(22.0)),
                            BuyCooksButton,
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("+"),
                                TextFont {
                                    font: font.clone(),
                                    font_size: 28.0,
                                    ..default()
                                },
                                TextColor(TEXT_WHITE),
                            ));
                        });
                    });
                    });
                });

                // Zone de scroll
                parent.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        overflow: Overflow::clip(),
                        padding: UiRect {
                            left: Val::Px(40.0),
                            right: Val::Px(40.0),
                            top: Val::Px(20.0),
                            bottom: Val::Px(30.0),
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
                            align_items: AlignItems::Center,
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
                            // Row pour "Cartes disponibles" + cooks disponibles + bouton
                            content.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                margin: UiRect::bottom(Val::Px(20.0)),
                                ..default()
                            }).with_children(|header_row| {
                                header_row.spawn((
                                    Text::new("* CARTES DISPONIBLES *"),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 24.0,
                                        ..default()
                                    },
                                    TextColor(TEXT_GOLD),
                                ));
                            });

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

                            // Zone code promo en bas
                            content.spawn((
                                Node {
                                    width: Val::Percent(90.0),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::all(Val::Px(20.0)),
                                    margin: UiRect::top(Val::Px(30.0)),
                                    row_gap: Val::Px(12.0),
                                    ..default()
                                },
                                BackgroundColor(PROMO_BG),
                                BorderRadius::all(Val::Px(14.0)),
                            )).with_children(|promo_section| {
                                promo_section.spawn((
                                    Text::new("=== CODE PROMO ==="),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 20.0,
                                        ..default()
                                    },
                                    TextColor(TEXT_GOLD),
                                ));

                                // Conteneur pour input + bouton
                                promo_section.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_direction: FlexDirection::Row,
                                    flex_wrap: FlexWrap::Wrap,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(10.0),
                                    row_gap: Val::Px(10.0),
                                    ..default()
                                }).with_children(|row| {
                                    // Champ de saisie visuel (maintenant un Button pour être cliquable)
                                    row.spawn((
                                        Button,
                                        Node {
                                            width: Val::Percent(100.0),
                                            max_width: Val::Px(320.0),
                                            height: Val::Px(45.0),
                                            justify_content: JustifyContent::FlexStart,
                                            align_items: AlignItems::Center,
                                            padding: UiRect::horizontal(Val::Px(15.0)),
                                            border: UiRect::all(Val::Px(2.0)),
                                            ..default()
                                        },
                                        BackgroundColor(PROMO_INPUT_BG),
                                        BorderColor(PROMO_INPUT_BORDER),
                                        BorderRadius::all(Val::Px(10.0)),
                                        PromoCodeInput,
                                    )).with_children(|input_box| {
                                        input_box.spawn(Node {
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        }).with_children(|row| {
                                            row.spawn((
                                                Text::new(if promo_state.input.is_empty() {
                                                    "Clique ici et tape...".to_string()
                                                } else {
                                                    promo_state.input.clone()
                                                }),
                                                TextFont {
                                                    font: font.clone(),
                                                    font_size: 16.0,
                                                    ..default()
                                                },
                                                TextColor(if promo_state.input.is_empty() {
                                                    Color::srgb(0.5, 0.5, 0.5)
                                                } else {
                                                    TEXT_WHITE
                                                }),
                                                PromoCodeInputText,
                                            ));
                                            row.spawn((
                                                Text::new("|"),
                                                TextFont {
                                                    font: font.clone(),
                                                    font_size: 16.0,
                                                    ..default()
                                                },
                                                TextColor(TEXT_WHITE),
                                                PromoCodeCursor,
                                                Visibility::Hidden,
                                            ));
                                        });
                                    });

                                    // Bouton valider
                                    row.spawn((
                                        Button,
                                        Node {
                                            width: Val::Percent(100.0),
                                            max_width: Val::Px(180.0),
                                            height: Val::Px(45.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(Val::Px(2.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.9, 0.7, 0.3, 0.95)),
                                        BorderColor(Color::srgba(1.0, 0.85, 0.35, 1.0)),
                                        BorderRadius::all(Val::Px(10.0)),
                                        PromoCodeButton,
                                    )).with_children(|btn| {
                                        btn.spawn((
                                            Text::new("Valider"),
                                            TextFont {
                                                font: font.clone(),
                                                font_size: 16.0,
                                                ..default()
                                            },
                                            TextColor(Color::BLACK),
                                        ));
                                    });
                                });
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
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut cursor_evr: EventReader<CursorMoved>,
    mut scroll_tracking: ResMut<ScrollTracking>,
    mut query_list: Query<(&mut ScrollingList, &Children)>,
    mut query_content: Query<&mut Node, (With<ScrollingListContent>, Without<ScrollingList>)>,
) {
    let mut scroll_delta = 0.0;

    if !keyboard.pressed(KeyCode::ShiftLeft) && !keyboard.pressed(KeyCode::ShiftRight) {
        for event in mouse_wheel_events.read() {
            scroll_delta += event.y * WHEEL_SCROLL_SPEED;
        }
    }

    let mut current_pos = None;
    if let Some(cursor) = cursor_evr.read().last() { current_pos = Some(cursor.position); }
    if let Some(touch) = touches.first_pressed_position() { current_pos = Some(touch); }

    let is_dragging = mouse_button.pressed(MouseButton::Left) || touches.iter().next().is_some();
    
    if is_dragging {
        if let Some(pos) = current_pos {
            if let Some(last) = scroll_tracking.last_position {
                scroll_delta += (pos.y - last.y) * TOUCH_SCROLL_SPEED;
            }
            scroll_tracking.last_position = Some(pos);
        }
    } else {
        scroll_tracking.last_position = None;
    }

    if scroll_delta != 0.0 {
        for (mut scrolling_list, children) in &mut query_list {
            scrolling_list.position += scroll_delta;
            scrolling_list.position = scrolling_list.position.min(0.0);

            for &child in children.iter() {
                if let Ok(mut content_node) = query_content.get_mut(child) {
                    content_node.top = Val::Px(scrolling_list.position);
                }
            }
        }
    }
}

fn horizontal_scroll_system(
    mut mouse_wheel_events: EventReader<MouseWheel>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut cursor_evr: EventReader<CursorMoved>,
    mut scroll_tracking: ResMut<HorizontalScrollTracking>,
    mut query_list: Query<(&mut HorizontalScrollingList, &ComputedNode, &Children)>,
    mut query_content: Query<(&mut Node, &ComputedNode), (With<HorizontalScrollingListContent>, Without<HorizontalScrollingList>)>,
) {
    let mut scroll_delta = 0.0;

    for event in mouse_wheel_events.read() {
        if event.x != 0.0 {
            scroll_delta += event.x * WHEEL_SCROLL_SPEED;
        } else if keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight) {
            scroll_delta += event.y * WHEEL_SCROLL_SPEED;
        }
    }

    let mut current_pos = None;
    if let Some(cursor) = cursor_evr.read().last() { current_pos = Some(cursor.position); }
    if let Some(touch) = touches.first_pressed_position() { current_pos = Some(touch); }

    let is_dragging = mouse_button.pressed(MouseButton::Left) || touches.iter().next().is_some();

    if is_dragging {
        if let Some(pos) = current_pos {
            if let Some(last) = scroll_tracking.last_position {
                scroll_delta += (pos.x - last.x) * TOUCH_SCROLL_SPEED;
            }
            scroll_tracking.last_position = Some(pos);
        }
    } else {
        scroll_tracking.last_position = None;
    }

    for (mut scrolling_list, container_node, children) in &mut query_list {
        let mut content_width = 0.0;
        for &child in children.iter() {
            if let Ok((_, content_node)) = query_content.get_mut(child) {
                content_width = content_node.size().x.max(content_width);
            }
        }

        let container_width = container_node.size().x;
        let max_scroll = (content_width - container_width).max(0.0);
        let min_pos = -max_scroll;

        if scroll_delta != 0.0 {
            scrolling_list.position = (scrolling_list.position + scroll_delta).clamp(min_pos, 0.0);
        } else if max_scroll <= 0.0 {
            scrolling_list.position = 0.0;
        } else {
            scrolling_list.position = scrolling_list.position.clamp(min_pos, 0.0);
        }

        let center_offset = if max_scroll <= 0.0 {
            (container_width - content_width) * 0.5
        } else {
            0.0
        };

        for &child in children.iter() {
            if let Ok((mut content_node, _)) = query_content.get_mut(child) {
                content_node.left = Val::Px(scrolling_list.position + center_offset);
            }
        }
    }
}

fn handle_shop_resize(
    mut resize_events: EventReader<bevy::window::WindowResized>,
    mut query_list: Query<(&mut ScrollingList, &Children)>,
    mut query_content: Query<&mut Node, (With<ScrollingListContent>, Without<ScrollingList>)>,
) {
    if resize_events.read().last().is_none() {
        return;
    }

    for (mut scrolling_list, children) in &mut query_list {
        scrolling_list.position = 0.0;
        for &child in children.iter() {
            if let Ok(mut content_node) = query_content.get_mut(child) {
                content_node.top = Val::Px(0.0);
            }
        }
    }
}

fn spawn_filter_button(parent: &mut ChildBuilder, label: &str, filter: CardFilter, font: Handle<Font>, current_filter: CardFilter) {
    let is_active = filter == current_filter;
    parent.spawn((
        Button,
        Node {
            width: Val::Px(140.0),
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
    let cost = match card.rarity.as_str() {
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

        parent
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceAround,
                margin: UiRect::bottom(Val::Px(10.0)),
                width: Val::Percent(100.0),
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
                    Text::new(format!("ELIXIR: {}", card.elixir_cost)),
                    TextFont {
                        font: font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.8, 0.4, 0.9)),
                ));
            });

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
                        Text::new(format!("HP: {}", health)),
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
                        Text::new(format!("ATK: {}", damage)),
                        TextFont {
                            font: font.clone(),
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.6, 0.0)),
                    ));
                }
            });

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
                BuyCardButton {
                    card_id: Some(card.id),
                    cost,
                },
            ))
            .with_children(|parent| {
                parent.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(2.0),
                    ..default()
                }).with_children(|col| {
                    col.spawn((
                        Text::new("ACHETER"),
                        TextFont {
                            font: font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(TEXT_GOLD),
                    ));

                    col.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    }).with_children(|row| {
                        row.spawn((
                            Node {
                                width: Val::Px(18.0),
                                height: Val::Px(18.0),
                                ..default()
                            },
                            ImageNode::new(asset_server.load("images/icons/cooks.png")),
                        ));

                        row.spawn((
                            Text::new(format!("{}", cost)),
                            TextFont {
                                font: font.clone(),
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(TEXT_GOLD),
                        ));
                    });
                });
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

fn rebuild_shop_ui_on_data_change(shop_state: Res<ShopState>, mut commands: Commands, asset_server: Res<AssetServer>, cooks: Res<CooksResource>, promo_state: Res<PromoCodeState>, query: Query<Entity, With<ShopScreen>>) {
    if shop_state.is_changed() && !shop_state.is_loading {
        for e in query.iter() {
            commands.entity(e).despawn_recursive();
        }
        setup_shop_ui(commands, asset_server, shop_state, cooks, promo_state);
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
