use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const SERVER_URL: &str = "http://127.0.0.1:3000";

pub fn server_url() -> &'static str {
    SERVER_URL
}

/// Client HTTP global partagé (avec connection pooling)
static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

fn get_client() -> &'static reqwest::Client {
    HTTP_CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .pool_max_idle_per_host(4)
            .pool_idle_timeout(std::time::Duration::from_secs(90))
            .build()
            .unwrap()
    })
}

#[derive(Serialize)]
struct RegisterRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Deserialize, Debug)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    #[allow(dead_code)]
    pub user_id: Option<i64>,
    pub token: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Serialize)]
struct VerifySessionRequest {
    token: String,
}

#[derive(Deserialize, Debug)]
pub struct VerifySessionResponse {
    pub success: bool,
    pub username: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct AvatarPresetsResponse {
    pub presets: Vec<String>,
}

#[derive(Serialize)]
struct SetAvatarPresetRequest {
    token: String,
    filename: String,
}

#[derive(Deserialize, Debug)]
pub struct SetAvatarPresetResponse {
    pub success: bool,
    pub message: String,
    pub icon_url: Option<String>,
}

#[derive(Serialize)]
struct ChangePasswordRequest {
    token: String,
    new_password: String,
}

#[derive(Deserialize, Debug)]
pub struct ChangePasswordResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Deserialize, Debug)]
pub struct UserCooksResponse {
    pub cooks: u32,
}

#[derive(Serialize)]
pub struct UpdateCooksRequest {
    pub cooks: u32,
}

#[derive(Serialize)]
struct ChangeUsernameRequest {
    token: String,
    new_username: String,
}

#[derive(Deserialize, Debug)]
pub struct ChangeUsernameResponse {
    pub success: bool,
    pub message: String,
}

/// Enregistre un nouveau compte sur le serveur
pub async fn register(username: String, password: String) -> Result<AuthResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/register", SERVER_URL))
        .json(&RegisterRequest { username, password })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let auth_response = response
        .json::<AuthResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(auth_response)
}

/// Se connecte au serveur
pub async fn login(username: String, password: String) -> Result<AuthResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/login", SERVER_URL))
        .json(&LoginRequest { username, password })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let auth_response = response
        .json::<AuthResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(auth_response)
}

/// Vérifie un token de session
pub async fn verify_session(token: String) -> Result<VerifySessionResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/verify_session", SERVER_URL))
        .json(&VerifySessionRequest { token })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let verify_response = response
        .json::<VerifySessionResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(verify_response)
}

/// Récupère la liste des avatars prédéfinis
pub async fn fetch_avatar_presets() -> Result<AvatarPresetsResponse, String> {
    let client = get_client();
    let response = client
        .get(format!("{}/avatars/presets", SERVER_URL))
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("Erreur lecture: {}", e))?;

    if !status.is_success() {
        return Err(format!("Erreur serveur: {} {}", status, body.trim()));
    }

    if body.trim().is_empty() {
        return Ok(AvatarPresetsResponse { presets: Vec::new() });
    }

    serde_json::from_str::<AvatarPresetsResponse>(&body)
        .map_err(|e| format!("Erreur parsing: {}", e))
}

/// Applique un avatar prédéfini
pub async fn set_avatar_preset(token: String, filename: String) -> Result<SetAvatarPresetResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/user/avatar_preset", SERVER_URL))
        .json(&SetAvatarPresetRequest { token, filename })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("Erreur lecture: {}", e))?;

    if !status.is_success() {
        return Err(format!("Erreur serveur: {} {}", status, body.trim()));
    }

    if body.trim().is_empty() {
        return Err("Réponse serveur vide".to_string());
    }

    serde_json::from_str::<SetAvatarPresetResponse>(&body)
        .map_err(|e| format!("Erreur parsing: {}", e))
}

#[derive(Serialize)]
struct UploadAvatarRequest {
    token: String,
    image_data: String,
    filename: String,
}

#[derive(Deserialize, Debug)]
pub struct UploadAvatarResponse {
    pub success: bool,
    pub message: String,
    pub icon_url: Option<String>,
}

/// Upload a custom avatar image (base64 encoded)
pub async fn upload_avatar(token: String, image_bytes: Vec<u8>, filename: String) -> Result<UploadAvatarResponse, String> {
    use base64::Engine;
    
    let image_data = base64::engine::general_purpose::STANDARD.encode(&image_bytes);
    
    let client = get_client();
    let response = client
        .post(format!("{}/user/avatar_upload", SERVER_URL))
        .json(&UploadAvatarRequest { token, image_data, filename })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("Erreur lecture: {}", e))?;

    if !status.is_success() {
        return Err(format!("Erreur serveur: {} {}", status, body.trim()));
    }

    if body.trim().is_empty() {
        return Err("Réponse serveur vide".to_string());
    }

    serde_json::from_str::<UploadAvatarResponse>(&body)
        .map_err(|e| format!("Erreur parsing: {}", e))
}

/// Télécharge une image depuis un URL
pub async fn fetch_image_bytes(url: String) -> Result<Vec<u8>, String> {
    let client = get_client();
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Erreur serveur: {}", response.status()));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Erreur lecture: {}", e))?;

    Ok(bytes.to_vec())
}

/// Change le mot de passe d'un utilisateur
pub async fn change_password(token: String, new_password: String) -> Result<ChangePasswordResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/user/change_password", SERVER_URL))
        .json(&ChangePasswordRequest { token, new_password })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let change_response = response
        .json::<ChangePasswordResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(change_response)
}

/// Change le pseudo d'un utilisateur
pub async fn change_username(token: String, new_username: String) -> Result<ChangeUsernameResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/user/change_username", SERVER_URL))
        .json(&ChangeUsernameRequest { token, new_username })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let change_response = response
        .json::<ChangeUsernameResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(change_response)
}

// ============================================================================
// Audio Settings API
// ============================================================================

#[derive(Serialize)]
struct GetAudioSettingsRequest {
    token: String,
}

#[derive(Deserialize, Debug)]
pub struct GetAudioSettingsResponse {
    pub success: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

#[derive(Serialize)]
struct UpdateAudioSettingsRequest {
    token: String,
    music_volume: f32,
    sfx_volume: f32,
}

#[derive(Deserialize, Debug)]
pub struct UpdateAudioSettingsResponse {
    pub success: bool,
    pub message: String,
}

/// Récupère les paramètres audio d'un utilisateur
pub async fn get_audio_settings(token: String) -> Result<GetAudioSettingsResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/user/audio_settings", SERVER_URL))
        .json(&GetAudioSettingsRequest { token })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let settings_response = response
        .json::<GetAudioSettingsResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(settings_response)
}

/// Met à jour les paramètres audio d'un utilisateur
pub async fn update_audio_settings(token: String, music_volume: f32, sfx_volume: f32) -> Result<UpdateAudioSettingsResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/user/audio_settings/update", SERVER_URL))
        .json(&UpdateAudioSettingsRequest { token, music_volume, sfx_volume })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    let update_response = response
        .json::<UpdateAudioSettingsResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(update_response)
}

// ============================================================================
// Game Data API - Static data for caching
// ============================================================================

/// Card data structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Card {
    pub id: i64,
    pub label: String,
    pub max_level: i32,
    pub range: Option<f32>,
    pub damage: Option<i32>,
    pub health: Option<i32>,
    pub level: i32,
    pub movement_speed: Option<f32>,
    pub attack_speed: Option<f32>,
    pub elixir_cost: i32,
    pub life_time: Option<f32>,
    pub radius: Option<f32>,
    #[serde(rename = "type")]
    pub card_type: String,
    pub rarity: String,
    pub icon_path: Option<String>,
}

/// Arena data structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Arena {
    pub id: i64,
    pub name: String,
    pub required_trophies: i32,
    pub icon_path: Option<String>,
}

/// Récupère toutes les cartes (pour cache)
pub async fn fetch_all_cards() -> Result<Vec<Card>, String> {
    let client = get_client();
    let response = client
        .get(format!("{}/cards", SERVER_URL))
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Server error: {}", response.status()));
    }

    let cards = response
        .json::<Vec<Card>>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(cards)
}

/// Récupère les cartes filtrées par type pour le shop
pub async fn fetch_cards_by_type(card_type: Option<String>) -> Result<Vec<Card>, String> {
    let client = get_client();
    let url = if let Some(ct) = card_type {
        format!("{}/cards?type={}", SERVER_URL, ct)
    } else {
        format!("{}/cards", SERVER_URL)
    };
    
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Server error: {}", response.status()));
    }

    let cards: Vec<Card> = response
        .json()
        .await
        .map_err(|e| format!("Erreur JSON: {}", e))?;

    Ok(cards)
}

/// Récupère toutes les arènes (pour cache)
pub async fn fetch_all_arenas() -> Result<Vec<Arena>, String> {
    let client = get_client();
    let response = client
        .get(format!("{}/arenas", SERVER_URL))
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Server error: {}", response.status()));
    }

    let arenas = response
        .json::<Vec<Arena>>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(arenas)
}

// ============================================================================
// Future endpoints (to be implemented)
// ============================================================================

// TODO: Add when server endpoints are ready
// pub async fn fetch_user_profile(token: &str) -> Result<UserProfile, String>
// pub async fn fetch_user_decks(token: &str) -> Result<Vec<Deck>, String>
// pub async fn create_deck(token: &str, label: &str) -> Result<i64, String>
// pub async fn update_deck(token: &str, deck_id: i64, cards: Vec<i64>) -> Result<(), String>
#[derive(Serialize)]
struct GameIdRequest {
    game_id: i64,
}

#[derive(Deserialize, Debug)]
pub struct GameActionResponse {
    pub success: bool,
    pub message: String,
}

pub async fn pause_game(game_id: i64, token: &str) -> Result<GameActionResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/game/pause", SERVER_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&GameIdRequest { game_id })    
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    response
        .json::<GameActionResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))
}

pub async fn quit_game(game_id: i64, token: &str) -> Result<GameActionResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/game/quit", SERVER_URL))
        .header("Authorization", format!("Bearer {}", token))
        .json(&GameIdRequest { game_id })    
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    response
        .json::<GameActionResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))
}

/// Récupérer le nombre de cooks de l'utilisateur connecté
pub async fn get_user_cooks(token: String) -> Result<u32, String> {
    let client = reqwest::Client::new();
    
    let response = client
        .get(format!("{}/api/user/cooks", server_url()))
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if response.status().is_success() {
        let user_cooks: UserCooksResponse = response
            .json()
            .await
            .map_err(|e| format!("Erreur parsing JSON: {}", e))?;
        
        Ok(user_cooks.cooks)
    } else {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        Err(format!("Erreur {}: {}", status, error_text))
    }
}

/// Mettre à jour le nombre de cooks de l'utilisateur connecté
pub async fn update_user_cooks(token: String, cooks: u32) -> Result<(), String> {
    let client = reqwest::Client::new();
    
    let request_body = UpdateCooksRequest { cooks };
    
    let response = client
        .post(format!("{}/api/user/cooks", server_url()))
        .header("Authorization", format!("Bearer {}", token))
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if response.status().is_success() {
        Ok(())
    } else {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        Err(format!("Erreur {}: {}", status, error_text))
    }
}

// ============================================================================
// User Cards API
// ============================================================================

#[derive(Serialize)]
struct UserCardsRequest {
    token: String,
}

#[derive(Deserialize, Debug)]
pub struct UserCardsResponse {
    pub success: bool,
    pub owned_card_ids: Vec<i64>,
    pub message: Option<String>,
}

/// Récupère les IDs des cartes possédées par l'utilisateur
pub async fn fetch_user_card_ids(token: &str) -> Result<UserCardsResponse, String> {
    let client = get_client();
    let response = client
        .post(format!("{}/user/cards", SERVER_URL))
        .json(&UserCardsRequest { token: token.to_string() })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Server error: {}", response.status()));
    }

    let user_cards_response = response
        .json::<UserCardsResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    Ok(user_cards_response)
}

#[derive(Serialize)]
struct BuyCardRequest {
    token: String,
    card_id: i64,
    cost: u32,
}

#[derive(Deserialize, Debug)]
struct BuyCardResponse {
    success: bool,
    message: Option<String>,
}

/// Achète une carte avec des cooks (lie la carte à l'utilisateur)
pub async fn buy_card(token: &str, card_id: i64, cost: u32) -> Result<(), String> {
    let client = get_client();
    let response = client
        .post(format!("{}/user/cards/buy", SERVER_URL))
        .json(&BuyCardRequest {
            token: token.to_string(),
            card_id,
            cost,
        })
        .send()
        .await
        .map_err(|e| format!("Erreur réseau: {}", e))?;

    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(format!("Erreur serveur: {}", error_text));
    }

    let buy_response = response
        .json::<BuyCardResponse>()
        .await
        .map_err(|e| format!("Erreur parsing: {}", e))?;

    if !buy_response.success {
        return Err(buy_response
            .message
            .unwrap_or_else(|| "Achat échoué".to_string()));
    }

    Ok(())
}
