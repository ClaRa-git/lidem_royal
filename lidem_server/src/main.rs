mod database;
mod services;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use database::DbPool;
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

use serde_json;
// use axum::Extension; // removed: not used

#[derive(Clone)]
struct AppState {
    db: DbPool,
}

#[derive(Deserialize)]
struct RegisterRequest {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct AuthResponse {
    success: bool,
    message: String,
    user_id: Option<i64>,
    token: Option<String>,
    icon_url: Option<String>,
}

#[derive(Deserialize)]
struct VerifySessionRequest {
    token: String,
}

#[derive(Serialize)]
struct VerifySessionResponse {
    success: bool,
    username: Option<String>,
    icon_url: Option<String>,
}

#[derive(Deserialize)]
struct ChangePasswordRequest {
    token: String,
    new_password: String,
}

#[derive(Serialize)]
struct ChangePasswordResponse {
    success: bool,
    message: String,
}

#[derive(Deserialize)]
struct ChangeUsernameRequest {
    token: String,
    new_username: String,
}

#[derive(Serialize)]
struct ChangeUsernameResponse {
    success: bool,
    message: String,
}

#[derive(Serialize)]
struct AvatarPresetsResponse {
    presets: Vec<String>,
}

#[derive(Deserialize)]
struct SetAvatarPresetRequest {
    token: String,
    filename: String,
}

#[derive(Serialize)]
struct SetAvatarPresetResponse {
    success: bool,
    message: String,
    icon_url: Option<String>,
}

#[derive(Deserialize)]
struct UploadAvatarRequest {
    token: String,
    image_data: String, // Base64 encoded image
    filename: String,
}

#[derive(Serialize)]
struct UploadAvatarResponse {
    success: bool,
    message: String,
    icon_url: Option<String>,
}

// Audio settings request/response structs
#[derive(Deserialize)]
struct GetAudioSettingsRequest {
    token: String,
}

#[derive(Serialize)]
struct GetAudioSettingsResponse {
    success: bool,
    music_volume: f32,
    sfx_volume: f32,
}

#[derive(Deserialize)]
struct UpdateAudioSettingsRequest {
    token: String,
    music_volume: f32,
    sfx_volume: f32,
}

#[derive(Serialize)]
struct UpdateAudioSettingsResponse {
    success: bool,
    message: String,
}

// Game-related request/response structs
#[derive(Deserialize)]
struct CreateGameRequest {
    user_id: i64,
    arena_id: i64,
}

#[derive(Serialize)]
struct CreateGameResponse {
    success: bool,
    message: String,
    game_id: Option<i64>,
}

#[derive(Serialize)]
struct AbandonGameResponse {
    success: bool,
    message: String,
}

#[derive(Deserialize)]
struct CompleteGameRequest {
    winner_id: Option<i64>,
    user_crowns: i8,
    opponent_crowns: i8,
    user_trophies_change: i32,
    opponent_trophies_change: i32,
    duration_seconds: i32,
}

#[derive(Serialize)]
struct CooksResponse {
    cooks: u32,
}

#[derive(Deserialize)]
struct UpdateCooksRequest {
    cooks: u32,
}

#[derive(Deserialize)]
struct PaginationQuery {
    #[serde(default = "default_limit")]
    limit: i64,
    #[serde(default)]
    offset: i64,
}

fn default_limit() -> i64 {
    10
}

// User cards request/response structs
#[derive(Deserialize)]
struct UserCardsRequest {
    token: String,
}

#[derive(Serialize)]
struct UserCardsResponse {
    success: bool,
    owned_card_ids: Vec<i64>,
    message: Option<String>,
}

#[derive(Deserialize)]
struct BuyCardRequest {
    token: String,
    card_id: i64,
    cost: u32,
}

#[derive(Serialize)]
struct BuyCardResponse {
    success: bool,
    message: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Charger les variables d'environnement depuis .env
    dotenvy::dotenv().ok();

    // Initialiser la DB
    let db = database::init_database()
        .await
        .expect("Failed to initialize database");
    println!("✓ Base de données serveur initialisée (MariaDB)");

    let state = AppState { db };

    // CORS pour permettre les requêtes du client
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Routes
    let app = Router::new()
        // Auth routes
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/verify_session", post(verify_session))
        .route("/user/change_password", post(change_password))
        .route("/user/change_username", post(change_username))
        .route("/avatars/presets", get(get_avatar_presets))
        .route("/user/avatar_preset", post(set_avatar_preset))
        .route("/user/avatar_upload", post(upload_avatar))
        // Audio settings routes
        .route("/user/audio_settings", post(get_audio_settings))
        .route("/user/audio_settings/update", post(update_audio_settings))
        .route("/user/cards", post(get_user_cards))
        .route("/user/cards/buy", post(buy_card))
        // Game data routes (for client cache)
        .route("/cards", get(get_cards))
        .route("/arenas", get(get_arenas))
        .route("/api/user/cooks", get(get_cooks))
        .route("/api/user/cooks", post(update_cooks))
        // Game/match routes
        .route("/games/create", post(create_game))
        .route("/games/:game_id/abandon", post(handle_abandon_game))
        .route("/games/:game_id/complete", post(complete_game))
        .route("/games/:id", get(get_game))
        .route("/games/:id/start", post(start_game_route))
        .route("/games/user/:user_id", get(get_user_games))
        .route("/games/user/:user_id/active", get(get_active_game))
        .route("/games/user/:user_id/stats", get(get_user_stats))
        .route("/game/pause", post(pause_game_route))
        .nest_service("/download_avatar", ServeDir::new("download_avatar"))
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("✓ Serveur démarré sur http://127.0.0.1:3000");
    println!("  - POST /register                    : Créer un compte");
    println!("  - POST /login                       : Se connecter");
    println!("  - POST /verify_session              : Vérifier un token de session");
    println!("  - POST /user/change_password        : Changer le mot de passe");
    println!("  - POST /user/change_username        : Changer le pseudo");
    println!("  - GET  /cards?type=<type>           : Récupérer les cartes (optionnel: filter par type)");
    println!("  - GET  /avatars/presets             : Liste des avatars prédéfinis");
    println!("  - POST /user/avatar_preset          : Appliquer un avatar prédéfini");
    println!("  - POST /user/audio_settings         : Récupérer les paramètres audio");
    println!("  - POST /user/audio_settings/update  : Mettre à jour les paramètres audio");
    println!("  - GET  /cards                       : Récupérer toutes les cartes");
    println!("  - GET  /arenas                      : Récupérer toutes les arènes");
    println!("  - POST /games/create                : Créer une partie");
    println!("  - GET  /games/:id                   : Récupérer une partie");
    println!("  - POST /games/:id/start             : Démarrer une partie");
    println!("  - POST /games/:id/complete          : Terminer une partie");
    println!("  - POST /games/:id/abandon           : Abandonner une partie");
    println!("  - GET  /games/user/:user_id         : Récupérer l'historique d'un joueur");
    println!("  - GET  /games/user/:user_id/active  : Récupérer la partie active");
    println!("  - GET  /games/user/:user_id/stats   : Récupérer les stats d'un joueur");

    axum::serve(listener, app).await?;
    Ok(())
}

/// Route POST /register
async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> impl IntoResponse {
    // Validation basique
    if payload.username.is_empty() || payload.password.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(AuthResponse {
                success: false,
                message: "Username et password requis".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        );
    }

    if payload.username.len() < 3 {
        return (
            StatusCode::BAD_REQUEST,
            Json(AuthResponse {
                success: false,
                message: "Username trop court (min 3 caractères)".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        );
    }

    if payload.password.len() < 6 {
        return (
            StatusCode::BAD_REQUEST,
            Json(AuthResponse {
                success: false,
                message: "Password trop court (min 6 caractères)".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        );
    }

    if payload.username.len() > 20 {
        return (
            StatusCode::BAD_REQUEST,
            Json(AuthResponse {
                success: false,
                message: "Username trop long (max 20 caractères)".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        );
    }

    if payload.password.len() > 30 {
        return (
            StatusCode::BAD_REQUEST,
            Json(AuthResponse {
                success: false,
                message: "Password trop long (max 30 caractères)".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        );
    }

    // Hash le password
    let password_hash = match bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST) {
        Ok(h) => h,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AuthResponse {
                    success: false,
                    message: "Erreur lors du hashage".to_string(),
                    user_id: None,
                    token: None,
                    icon_url: None,
                }),
            )
        }
    };

    // Créer l'utilisateur
    match services::user_service::create_user(&state.db, &payload.username, &password_hash).await {
        Ok(user_id) => {
            println!(
                "✓ Nouvel utilisateur créé: {} (ID: {})",
                payload.username, user_id
            );

            // Créer une session
            let token = services::session_service::create_session(&state.db, user_id, &payload.username)
                .await
                .ok();

            (
                StatusCode::CREATED,
                Json(AuthResponse {
                    success: true,
                    message: "Compte créé avec succès".to_string(),
                    user_id: Some(user_id),
                    token,
                    icon_url: None,
                }),
            )
        }
        Err(_) => (
            StatusCode::CONFLICT,
            Json(AuthResponse {
                success: false,
                message: "Username déjà pris".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        ),
    }
}

async fn extract_user_id(
    headers: &HeaderMap,
    state: &AppState,
) -> Result<i64, StatusCode> {
    // Récupérer le header Authorization
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Format attendu : "Bearer <token>"
    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Vérifier la session
    let session_data = services::session_service::verify_session(&state.db, token)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Récupérer l'utilisateur
    let user = services::user_service::get_user_by_username(&state.db, &session_data.username)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    Ok(user.id)
}

/// Route POST /login
async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    // Validation basique
    if payload.username.is_empty() || payload.password.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(AuthResponse {
                success: false,
                message: "Username et password requis".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        );
    }

    // Récupérer l'utilisateur
    let user = match services::user_service::get_user_by_username(&state.db, &payload.username).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(AuthResponse {
                    success: false,
                    message: "Username ou password incorrect".to_string(),
                    user_id: None,
                    token: None,
                    icon_url: None,
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AuthResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                    user_id: None,
                    token: None,
                    icon_url: None,
                }),
            )
        }
    };

    // Vérifier le password
    let password_valid = bcrypt::verify(&payload.password, &user.password_hash).unwrap_or(false);

    if password_valid {
        println!("✓ Login réussi: {} (ID: {})", user.username, user.id);

        // Créer une session
        let token = services::session_service::create_session(&state.db, user.id, &user.username)
            .await
            .ok();

        (
            StatusCode::OK,
            Json(AuthResponse {
                success: true,
                message: "Login réussi".to_string(),
                user_id: Some(user.id),
                token,
                icon_url: user.icon_url.clone(),
            }),
        )
    } else {
        (
            StatusCode::UNAUTHORIZED,
            Json(AuthResponse {
                success: false,
                message: "Username ou password incorrect".to_string(),
                user_id: None,
                token: None,
                icon_url: None,
            }),
        )
    }
}

/// Route POST /verify_session
async fn verify_session(
    State(state): State<AppState>,
    Json(payload): Json<VerifySessionRequest>,
) -> impl IntoResponse {
    match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(session_data)) => {
            let icon_url = match services::user_service::get_user_by_username(&state.db, &session_data.username).await {
                Ok(Some(user)) => user.icon_url,
                _ => None,
            };

            (
                StatusCode::OK,
                Json(VerifySessionResponse {
                    success: true,
                    username: Some(session_data.username),
                    icon_url,
                }),
            )
        }
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(VerifySessionResponse {
                success: false,
                username: None,
                icon_url: None,
            }),
        ),
    }
}

/// Route GET /avatars/presets
async fn get_avatar_presets() -> impl IntoResponse {
    let mut presets = Vec::new();
    let entries = match std::fs::read_dir("download_avatar") {
        Ok(entries) => entries,
        Err(_) => {
            return (
                StatusCode::OK,
                Json(AvatarPresetsResponse { presets }),
            )
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext = ext.to_lowercase();
            if ext != "png" && ext != "jpg" && ext != "jpeg" {
                continue;
            }
        } else {
            continue;
        }

        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            presets.push(name.to_string());
        }
    }

    presets.sort();

    (
        StatusCode::OK,
        Json(AvatarPresetsResponse { presets }),
    )
}

/// Route POST /user/avatar_preset
async fn set_avatar_preset(
    State(state): State<AppState>,
    Json(payload): Json<SetAvatarPresetRequest>,
) -> impl IntoResponse {
    let filename = std::path::Path::new(&payload.filename)
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string());

    let Some(filename) = filename else {
        return (
            StatusCode::BAD_REQUEST,
            Json(SetAvatarPresetResponse {
                success: false,
                message: "Nom de fichier invalide".to_string(),
                icon_url: None,
            }),
        );
    };

    let file_path = std::path::Path::new("download_avatar").join(&filename);
    if !file_path.exists() {
        return (
            StatusCode::NOT_FOUND,
            Json(SetAvatarPresetResponse {
                success: false,
                message: "Fichier introuvable".to_string(),
                icon_url: None,
            }),
        );
    }

    let session = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(s)) => s,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(SetAvatarPresetResponse {
                    success: false,
                    message: "Session invalide".to_string(),
                    icon_url: None,
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(SetAvatarPresetResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                    icon_url: None,
                }),
            )
        }
    };

    let user = match services::user_service::get_user_by_username(&state.db, &session.username).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(SetAvatarPresetResponse {
                    success: false,
                    message: "Utilisateur introuvable".to_string(),
                    icon_url: None,
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(SetAvatarPresetResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                    icon_url: None,
                }),
            )
        }
    };

    let icon_url = format!("/download_avatar/{}", filename);
    match services::user_service::update_icon(&state.db, user.id, &icon_url).await {
        Ok(()) => (
            StatusCode::OK,
            Json(SetAvatarPresetResponse {
                success: true,
                message: "Avatar mis à jour".to_string(),
                icon_url: Some(icon_url),
            }),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(SetAvatarPresetResponse {
                success: false,
                message: "Erreur serveur".to_string(),
                icon_url: None,
            }),
        ),
    }
}

/// Route POST /user/avatar_upload - Upload a custom avatar image
async fn upload_avatar(
    State(state): State<AppState>,
    Json(payload): Json<UploadAvatarRequest>,
) -> impl IntoResponse {
    use base64::Engine;

    // Verify session
    let username = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(session_data)) => session_data.username,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(UploadAvatarResponse {
                    success: false,
                    message: "Session invalide".to_string(),
                    icon_url: None,
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(UploadAvatarResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                    icon_url: None,
                }),
            )
        }
    };

    // Get user
    let user = match services::user_service::get_user_by_username(&state.db, &username).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(UploadAvatarResponse {
                    success: false,
                    message: "Utilisateur introuvable".to_string(),
                    icon_url: None,
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(UploadAvatarResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                    icon_url: None,
                }),
            )
        }
    };

    // Decode base64 image
    let image_bytes = match base64::engine::general_purpose::STANDARD.decode(&payload.image_data) {
        Ok(bytes) => bytes,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(UploadAvatarResponse {
                    success: false,
                    message: "Données d'image invalides".to_string(),
                    icon_url: None,
                }),
            )
        }
    };

    // Validate image size (max 5MB)
    if image_bytes.len() > 5 * 1024 * 1024 {
        return (
            StatusCode::BAD_REQUEST,
            Json(UploadAvatarResponse {
                success: false,
                message: "Image trop volumineuse (max 5MB)".to_string(),
                icon_url: None,
            }),
        );
    }

    // Generate unique filename with user ID
    let extension = std::path::Path::new(&payload.filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png")
        .to_lowercase();
    
    if extension != "png" && extension != "jpg" && extension != "jpeg" {
        return (
            StatusCode::BAD_REQUEST,
            Json(UploadAvatarResponse {
                success: false,
                message: "Format d'image non supporté (png, jpg uniquement)".to_string(),
                icon_url: None,
            }),
        );
    }

    let unique_filename = format!("user_{}_{}.{}", user.id, chrono::Utc::now().timestamp(), extension);
    let file_path = std::path::Path::new("download_avatar").join(&unique_filename);

    // Ensure download_avatar directory exists
    if let Err(_) = std::fs::create_dir_all("download_avatar") {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(UploadAvatarResponse {
                success: false,
                message: "Erreur lors de la création du dossier".to_string(),
                icon_url: None,
            }),
        );
    }

    // Write file
    if let Err(_) = std::fs::write(&file_path, &image_bytes) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(UploadAvatarResponse {
                success: false,
                message: "Erreur lors de l'enregistrement de l'image".to_string(),
                icon_url: None,
            }),
        );
    }

    // Update user icon_url in database
    let icon_url = format!("/download_avatar/{}", unique_filename);
    match services::user_service::update_icon(&state.db, user.id, &icon_url).await {
        Ok(()) => {
            println!("✓ Avatar uploadé pour l'utilisateur {} : {}", username, icon_url);
            (
                StatusCode::OK,
                Json(UploadAvatarResponse {
                    success: true,
                    message: "Avatar mis à jour".to_string(),
                    icon_url: Some(icon_url),
                }),
            )
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(UploadAvatarResponse {
                success: false,
                message: "Erreur serveur".to_string(),
                icon_url: None,
            }),
        ),
    }
}

/// Route POST /user/change_password
async fn change_password(
    State(state): State<AppState>,
    Json(payload): Json<ChangePasswordRequest>,
) -> impl IntoResponse {
    if payload.new_password.len() < 6 {
        return (
            StatusCode::BAD_REQUEST,
            Json(ChangePasswordResponse {
                success: false,
                message: "Mot de passe trop court (min 6 caractères)".to_string(),
            }),
        );
    }

    if payload.new_password.len() > 30 {
        return (
            StatusCode::BAD_REQUEST,
            Json(ChangePasswordResponse {
                success: false,
                message: "Mot de passe trop long (max 30 caractères)".to_string(),
            }),
        );
    }

    let username = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(session_data)) => session_data.username,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ChangePasswordResponse {
                    success: false,
                    message: "Session invalide".to_string(),
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ChangePasswordResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                }),
            )
        }
    };

    let user = match services::user_service::get_user_by_username(&state.db, &username).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ChangePasswordResponse {
                    success: false,
                    message: "Utilisateur introuvable".to_string(),
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ChangePasswordResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                }),
            )
        }
    };

    let password_hash = match bcrypt::hash(&payload.new_password, bcrypt::DEFAULT_COST) {
        Ok(hash) => hash,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ChangePasswordResponse {
                    success: false,
                    message: "Erreur lors du hashage".to_string(),
                }),
            )
        }
    };

    match services::user_service::update_password(&state.db, user.id, &password_hash).await {
        Ok(true) => (
            StatusCode::OK,
            Json(ChangePasswordResponse {
                success: true,
                message: "Votre mot de passe a bien été modifié".to_string(),
            }),
        ),
        Ok(false) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ChangePasswordResponse {
                success: false,
                message: "Impossible de modifier le mot de passe".to_string(),
            }),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ChangePasswordResponse {
                success: false,
                message: "Erreur serveur".to_string(),
            }),
        ),
    }
}

/// Route POST /user/change_username
async fn change_username(
    State(state): State<AppState>,
    Json(payload): Json<ChangeUsernameRequest>,
) -> impl IntoResponse {
    let new_username = payload.new_username.trim();
    
    if new_username.len() < 3 {
        return (
            StatusCode::BAD_REQUEST,
            Json(ChangeUsernameResponse {
                success: false,
                message: "Pseudo trop court (min 3 caractères)".to_string(),
            }),
        );
    }

    if new_username.len() > 20 {
        return (
            StatusCode::BAD_REQUEST,
            Json(ChangeUsernameResponse {
                success: false,
                message: "Pseudo trop long (max 20 caractères)".to_string(),
            }),
        );
    }

    let username = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(session_data)) => session_data.username,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ChangeUsernameResponse {
                    success: false,
                    message: "Session invalide".to_string(),
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ChangeUsernameResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                }),
            )
        }
    };

    // Vérifier si le nouveau pseudo est déjà pris
    if let Ok(Some(_)) = services::user_service::get_user_by_username(&state.db, new_username).await {
        if new_username != username.as_str() {
            return (
                StatusCode::CONFLICT,
                Json(ChangeUsernameResponse {
                    success: false,
                    message: "Ce pseudo est déjà utilisé".to_string(),
                }),
            );
        }
    }

    let user = match services::user_service::get_user_by_username(&state.db, &username).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(ChangeUsernameResponse {
                    success: false,
                    message: "Utilisateur introuvable".to_string(),
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ChangeUsernameResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                }),
            )
        }
    };

    match services::user_service::update_username(&state.db, user.id, new_username).await {
        Ok(true) => {
            // Mettre à jour aussi la session avec le nouveau username
            let _ = services::session_service::update_session_username(&state.db, &payload.token, new_username).await;
            (
                StatusCode::OK,
                Json(ChangeUsernameResponse {
                    success: true,
                    message: "Votre pseudo a bien été modifié".to_string(),
                }),
            )
        }
        Ok(false) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ChangeUsernameResponse {
                success: false,
                message: "Impossible de modifier le pseudo".to_string(),
            }),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ChangeUsernameResponse {
                success: false,
                message: "Erreur serveur".to_string(),
            }),
        ),
    }
}

/// Query parameter for card filtering
#[derive(Deserialize)]
struct CardQuery {
    #[serde(rename = "type")]
    card_type: Option<String>,
}

/// Route GET /cards - Fetch all cards (for client cache) with optional type filter
async fn get_cards(
    State(state): State<AppState>,
    Query(query): Query<CardQuery>,
) -> impl IntoResponse {
    let result = if let Some(ref card_type) = query.card_type {
        services::card_service::get_cards_by_type(&state.db, card_type).await
    } else {
        services::card_service::get_all_cards(&state.db).await
    };
    
    match result {
        Ok(cards) => {
            println!("✓ GET /cards: {} cartes trouvées (filter: {:?})", cards.len(), query.card_type);
            (StatusCode::OK, Json(cards))
        }
        Err(e) => {
            eprintln!("✗ GET /cards erreur: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(Vec::new()),
            )
        }
    }
}

/// Route GET /arenas - Fetch all arenas (for client cache)
async fn get_arenas(State(state): State<AppState>) -> impl IntoResponse {
    match services::arena_service::get_all_arenas(&state.db).await {
        Ok(arenas) => (StatusCode::OK, Json(arenas)),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Vec::new()),
        ),
    }
}

/// Route POST /user/cards - Fetch user's owned card IDs
async fn get_user_cards(
    State(state): State<AppState>,
    Json(payload): Json<UserCardsRequest>,
) -> impl IntoResponse {
    // Vérifier la session
    let session = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(s)) => s,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(UserCardsResponse {
                    success: false,
                    owned_card_ids: vec![],
                    message: Some("Session invalide".to_string()),
                }),
            );
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(UserCardsResponse {
                    success: false,
                    owned_card_ids: vec![],
                    message: Some("Erreur serveur".to_string()),
                }),
            );
        }
    };

    // Récupérer les IDs des cartes de l'utilisateur
    match services::card_service::get_user_card_ids(&state.db, session.user_id).await {
        Ok(card_ids) => (
            StatusCode::OK,
            Json(UserCardsResponse {
                success: true,
                owned_card_ids: card_ids,
                message: None,
            }),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(UserCardsResponse {
                success: false,
                owned_card_ids: vec![],
                message: Some("Erreur lors de la récupération des cartes".to_string()),
            }),
        ),
    }
}

/// Route POST /user/cards/buy - Acheter une carte avec des cooks
async fn buy_card(
    State(state): State<AppState>,
    Json(payload): Json<BuyCardRequest>,
) -> impl IntoResponse {
    // Vérifier la session
    let session = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(s)) => s,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(BuyCardResponse {
                    success: false,
                    message: Some("Session invalide".to_string()),
                }),
            );
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(BuyCardResponse {
                    success: false,
                    message: Some("Erreur serveur".to_string()),
                }),
            );
        }
    };

    let user_id = session.user_id;

    // Vérifier que l'utilisateur a assez de cooks
    let cooks_row: Result<(i32,), _> = sqlx::query_as("SELECT cooks FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&*state.db)
        .await;

    let current_cooks = match cooks_row {
        Ok((c,)) => c,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(BuyCardResponse {
                    success: false,
                    message: Some("Erreur lors de la récupération des cooks".to_string()),
                }),
            );
        }
    };

    let cost = payload.cost as i32;
    if current_cooks < cost {
        return (
            StatusCode::BAD_REQUEST,
            Json(BuyCardResponse {
                success: false,
                message: Some(format!(
                    "Pas assez de cooks (besoin: {}, possédé: {})",
                    cost, current_cooks
                )),
            }),
        );
    }

    // Vérifier que la carte existe
    if services::card_service::get_card_by_id(&state.db, payload.card_id)
        .await
        .ok()
        .flatten()
        .is_none()
    {
        return (
            StatusCode::BAD_REQUEST,
            Json(BuyCardResponse {
                success: false,
                message: Some("Carte introuvable".to_string()),
            }),
        );
    }

    // Déduire les cooks et ajouter la carte à l'utilisateur (transaction)
    if let Err(e) = sqlx::query("UPDATE users SET cooks = cooks - ? WHERE id = ?")
        .bind(cost)
        .bind(user_id)
        .execute(&*state.db)
        .await
    {
        eprintln!("Erreur déduction cooks: {:?}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(BuyCardResponse {
                success: false,
                message: Some("Erreur lors de l'achat".to_string()),
            }),
        );
    }

    if let Err(e) = services::card_service::give_card_to_user(&state.db, user_id, payload.card_id, 1).await {
        eprintln!("Erreur ajout carte: {:?}", e);
        // Rollback des cooks si l'ajout de carte échoue
        let _ = sqlx::query("UPDATE users SET cooks = cooks + ? WHERE id = ?")
            .bind(cost)
            .bind(user_id)
            .execute(&*state.db)
            .await;
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(BuyCardResponse {
                success: false,
                message: Some("Erreur lors de l'ajout de la carte".to_string()),
            }),
        );
    }

    (
        StatusCode::OK,
        Json(BuyCardResponse {
            success: true,
            message: None,
        }),
    )
}

// ==================== GAME ROUTES ====================

/// Route POST /games/create - Create a new game
async fn create_game(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateGameRequest>,
) -> impl IntoResponse {
    // Vérifier l'authentification
    let token = match headers.get("Authorization")
        .and_then(|h: &HeaderValue| h.to_str().ok()) // Type explicite
        .and_then(|h: &str| h.strip_prefix("Bearer ")) { // Type explicite
        Some(token) => token,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(CreateGameResponse {
                    success: false,
                    message: "Token manquant".to_string(),
                    game_id: None,
                }),
            );
        }
    };

    // Vérifier que l'utilisateur existe et récupérer ses informations
    let user_id = match verify_token_and_get_user_id(&state.db, token).await {
        Ok(user_id) => user_id,
        Err(_) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(CreateGameResponse {
                    success: false,
                    message: "Token invalide".to_string(),
                    game_id: None,
                }),
            );
        }
    };

    match services::game_service::create_game(
        &state.db,
        user_id,
        None, // Pas d'adversaire pour l'instant (IA ou matchmaking plus tard)
        payload.arena_id,
        None, // Pas de deck spécifique pour l'instant
        None, // Pas de deck adversaire
    )
    .await
    {
        Ok(game_id) => {
            println!("✓ Nouvelle partie créée: ID {} pour utilisateur {}", game_id, user_id);
            
            // Démarrer automatiquement la partie
            let _ = services::game_service::start_game(&state.db, game_id).await;
            
            (
                StatusCode::CREATED,
                Json(CreateGameResponse {
                    success: true,
                    message: "Partie créée avec succès".to_string(),
                    game_id: Some(game_id),
                }),
            )
        }
        Err(e) => {
            eprintln!("❌ Erreur lors de la création de la partie: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(CreateGameResponse {
                    success: false,
                    message: "Erreur lors de la création de la partie".to_string(),
                    game_id: None,
                }),
            )
        }
    }
}

/// Route POST /games/:game_id/abandon - Abandon a game
async fn abandon_game(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(game_id): axum::extract::Path<i64>,
) -> impl IntoResponse {
    let token = match headers.get("Authorization")
        .and_then(|h: &HeaderValue| h.to_str().ok())
        .and_then(|h: &str| h.strip_prefix("Bearer ")) {
        Some(token) => token,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(AbandonGameResponse {
                    success: false,
                    message: "Token manquant".to_string(),
                }),
            );
        }
    };

    // Vérifier le token
    if verify_token_and_get_user_id(&state.db, token).await.is_err() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(AbandonGameResponse {
                success: false,
                message: "Token invalide".to_string(),
            }),
        );
    }

    match services::game_service::abandon_game(&state.db, game_id).await {
        Ok(_) => {
            println!("✓ Partie {} abandonnée", game_id);
            (
                StatusCode::OK,
                Json(AbandonGameResponse {
                    success: true,
                    message: "Partie abandonnée avec succès".to_string(),
                }),
            )
        }
        Err(e) => {
            eprintln!("❌ Erreur lors de l'abandon: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AbandonGameResponse {
                    success: false,
                    message: "Erreur lors de l'abandon".to_string(),
                }),
            )
        }
    }
}

/// Route POST /games/:game_id/complete - Complete a game
async fn complete_game(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(game_id): axum::extract::Path<i64>,
    Json(payload): Json<CompleteGameRequest>,
) -> impl IntoResponse {
    let token = match headers.get("Authorization")
        .and_then(|h: &HeaderValue| h.to_str().ok())
        .and_then(|h: &str| h.strip_prefix("Bearer ")) {
        Some(token) => token,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(AbandonGameResponse {
                    success: false,
                    message: "Token manquant".to_string(),
                }),
            );
        }
    };

    // Vérifier le token
    if verify_token_and_get_user_id(&state.db, token).await.is_err() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(AbandonGameResponse {
                success: false,
                message: "Token invalide".to_string(),
            }),
        );
    }

    match services::game_service::complete_game(
        &state.db,
        game_id,
        payload.winner_id,
        payload.user_crowns,
        payload.opponent_crowns,
        payload.user_trophies_change,
        payload.opponent_trophies_change,
        payload.duration_seconds,
        None, // replay_data pour l'instant
    ).await {
        Ok(_) => {
            println!("✓ Partie {} terminée", game_id);
            (
                StatusCode::OK,
                Json(AbandonGameResponse {
                    success: true,
                    message: "Partie terminée avec succès".to_string(),
                }),
            )
        }
        Err(e) => {
            eprintln!("❌ Erreur lors de la fin de partie: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AbandonGameResponse {
                    success: false,
                    message: "Erreur lors de la fin de partie".to_string(),
                }),
            )
        }
    }
}

/// Ajouter ces structures pour les réponses d'erreur
#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

/// Route GET /games/:id - Get game by ID
async fn get_game(
    State(state): State<AppState>,
    Path(game_id): Path<i64>,
) -> impl IntoResponse {
    match services::game_service::get_game_by_id(&state.db, game_id).await {
        Ok(Some(game)) => (StatusCode::OK, Json(serde_json::to_value(game).unwrap())),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "Game not found"
        }))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
            "error": "Internal server error"
        }))),
    }
}

/// Route GET /games/user/:user_id/active - Get active game for user
async fn get_active_game(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> impl IntoResponse {
    match services::game_service::get_active_game(&state.db, user_id).await {
        Ok(Some(game)) => (StatusCode::OK, Json(serde_json::to_value(game).unwrap())),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "No active game found"
        }))),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
            "error": "Internal server error"
        }))),
    }
}

/// Route GET /games/user/:user_id/stats - Get user game statistics
async fn get_user_stats(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
) -> impl IntoResponse {
    match services::game_service::get_user_stats(&state.db, user_id).await {
        Ok(stats) => (StatusCode::OK, Json(serde_json::to_value(stats).unwrap())),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
            "error": "Internal server error"
        }))),
    }
}

async fn get_cooks(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<CooksResponse>, StatusCode> {
    let user_id = extract_user_id(&headers, &state).await?;

    let row: (i32,) = sqlx::query_as("SELECT cooks FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_one(&*state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(CooksResponse {
        cooks: row.0 as u32,
    }))
}

async fn update_cooks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdateCooksRequest>,
) -> Result<StatusCode, StatusCode> {
    let user_id = extract_user_id(&headers, &state).await?;

    sqlx::query("UPDATE users SET cooks = ? WHERE id = ?")
        .bind(payload.cooks as i32)
        .bind(user_id)
        .execute(&*state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}


/// Route POST /user/audio_settings - Get user audio settings
async fn get_audio_settings(
    State(state): State<AppState>,
    Json(payload): Json<GetAudioSettingsRequest>,
) -> impl IntoResponse {
    // Verify session and get username
    let username = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(session_data)) => session_data.username,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(GetAudioSettingsResponse {
                    success: false,
                    music_volume: 0.5,
                    sfx_volume: 0.5,
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(GetAudioSettingsResponse {
                    success: false,
                    music_volume: 0.5,
                    sfx_volume: 0.5,
                }),
            )
        }
    };

    let _user = match services::user_service::get_user_by_username(&state.db, &username).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(GetAudioSettingsResponse {
                    success: false,
                    music_volume: 0.5,
                    sfx_volume: 0.5,
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(GetAudioSettingsResponse {
                    success: false,
                    music_volume: 0.5,
                    sfx_volume: 0.5,
                }),
            )
        }
    };

    // Pour l'instant, retourner des valeurs par défaut
    // TODO: Ajouter une table audio_settings en base de données
    (
        StatusCode::OK,
        Json(GetAudioSettingsResponse {
            success: true,
            music_volume: 0.5, // Valeur par défaut
            sfx_volume: 0.5,   // Valeur par défaut
        }),
    )
}

/// Route POST /user/audio_settings/update - Update user audio settings
async fn update_audio_settings(
    State(state): State<AppState>,
    Json(payload): Json<UpdateAudioSettingsRequest>,
) -> impl IntoResponse {
    let username = match services::session_service::verify_session(&state.db, &payload.token).await {
        Ok(Some(session_data)) => session_data.username,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(UpdateAudioSettingsResponse {
                    success: false,
                    message: "Session invalide".to_string(),
                }),
            )
        }
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(UpdateAudioSettingsResponse {
                    success: false,
                    message: "Erreur serveur".to_string(),
                }),
            )
        }
    };

    // Validation des valeurs
    if payload.music_volume < 0.0 || payload.music_volume > 1.0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(UpdateAudioSettingsResponse {
                success: false,
                message: "Volume musique invalide (0.0-1.0)".to_string(),
            }),
        );
    }

    if payload.sfx_volume < 0.0 || payload.sfx_volume > 1.0 {
        return (
            StatusCode::BAD_REQUEST,
            Json(UpdateAudioSettingsResponse {
                success: false,
                message: "Volume SFX invalide (0.0-1.0)".to_string(),
            }),
        );
    }

    // Pour l'instant, juste retourner succès
    // TODO: Sauvegarder en base de données
    println!("✓ Paramètres audio mis à jour pour {}: music={}, sfx={}", 
             username, payload.music_volume, payload.sfx_volume);

    (
        StatusCode::OK,
        Json(UpdateAudioSettingsResponse {
            success: true,
            message: "Paramètres audio mis à jour".to_string(),
        }),
    )
}

/// Helper function to verify token and get user ID
async fn verify_token_and_get_user_id(pool: &DbPool, token: &str) -> Result<i64, sqlx::Error> {
    let result = sqlx::query!(
        "SELECT user_id FROM sessions WHERE token = ? AND expires_at > NOW()",
        token
    )
    .fetch_optional(pool.as_ref())
    .await?;

    match result {
        Some(row) => Ok(row.user_id),
        None => Err(sqlx::Error::RowNotFound),
    }
}

/// Route POST /games/:id/start - Start a game
async fn start_game_route(
    State(state): State<AppState>,
    Path(game_id): Path<i64>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let token = match headers.get("Authorization")
        .and_then(|h: &HeaderValue| h.to_str().ok())
        .and_then(|h: &str| h.strip_prefix("Bearer ")) {
        Some(token) => token,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(AbandonGameResponse {
                    success: false,
                    message: "Token manquant".to_string(),
                }),
            );
        }
    };

    // Vérifier le token
    if verify_token_and_get_user_id(&state.db, token).await.is_err() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(AbandonGameResponse {
                success: false,
                message: "Token invalide".to_string(),
            }),
        );
    }

    match services::game_service::start_game(&state.db, game_id).await {
        Ok(_) => {
            println!("✓ Partie {} démarrée", game_id);
            (
                StatusCode::OK,
                Json(AbandonGameResponse {
                    success: true,
                    message: "Partie démarrée avec succès".to_string(),
                }),
            )
        }
        Err(e) => {
            eprintln!("❌ Erreur lors du démarrage: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(AbandonGameResponse {
                    success: false,
                    message: "Erreur lors du démarrage".to_string(),
                }),
            )
        }
    }
}

/// Route GET /games/user/:user_id - Get user games with pagination
async fn get_user_games(
    State(state): State<AppState>,
    Path(user_id): Path<i64>,
    Query(pagination): Query<PaginationQuery>,
) -> impl IntoResponse {
    match services::game_service::get_user_games(
        &state.db,
        user_id,
        pagination.limit,
        pagination.offset,
    ).await {
        Ok(games) => (StatusCode::OK, Json(games)),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Vec::new()),
        ),
    }
}

/// Abandon game request structure
#[derive(Debug, Deserialize)]
struct AbandonGameRequest {
    opponent_id: Option<i64>,
    user_deck_id: Option<i64>,
    user_trophies_change: Option<i32>,
    opponent_trophies_change: Option<i32>,
    duration_seconds: Option<i32>,
    replay_data: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PauseGameRequest {
    game_id: i64,
    paused: bool,
}

#[derive(Debug, Serialize)]
struct GameActionResponse {
    success: bool,
    message: String,
}

/// Remplacer (ou adapter) le handler actuel /games/:id/abandon par quelque chose comme :
async fn handle_abandon_game(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(game_id): Path<i64>,
    Json(payload): Json<AbandonGameRequest>,
) -> impl IntoResponse {
    // Vérifier l'Authorization header
    let token = match headers.get("Authorization")
        .and_then(|h: &HeaderValue| h.to_str().ok())
        .and_then(|s: &str| s.strip_prefix("Bearer ")) {
        Some(t) => t,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(AbandonGameResponse {
                    success: false,
                    message: "Token manquant".to_string(),
                }),
            );
        }
    };

    // Vérifier le token
    if verify_token_and_get_user_id(&state.db, token).await.is_err() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(AbandonGameResponse {
                success: false,
                message: "Token invalide".to_string(),
            }),
        );
    }

    // Mettre à jour uniquement les champs fournis (COALESCE garde la valeur existante si NULL)
    let res = sqlx::query(
         r#"
         UPDATE games SET
             status = 'abandoned',
             opponent_id = COALESCE(?, opponent_id),
             user_deck_id = COALESCE(?, user_deck_id),
             user_trophies_change = COALESCE(?, user_trophies_change),
             opponent_trophies_change = COALESCE(?, opponent_trophies_change),
             -- if payload.duration_seconds is NULL, compute elapsed seconds since created_at
             duration_seconds = COALESCE(?, TIMESTAMPDIFF(SECOND, created_at, NOW())),
             replay_data = COALESCE(?, replay_data),
             updated_at = NOW()
         WHERE id = ?
         "#,
     )
     .bind(payload.opponent_id)
     .bind(payload.user_deck_id)
     .bind(payload.user_trophies_change)
     .bind(payload.opponent_trophies_change)
     .bind(payload.duration_seconds) // may be NULL -> SQL will use TIMESTAMPDIFF(...)
     .bind(payload.replay_data)
     .bind(game_id)
     .execute(state.db.as_ref())
     .await;
 
     match res {
         Ok(_) => (
             StatusCode::OK,
             Json(AbandonGameResponse {
                 success: true,
                 message: "Partie abandonnée avec succès".to_string(),
             }),
         ),
         Err(e) => {
             eprintln!("DB error on abandon: {}", e);
             (
                 StatusCode::INTERNAL_SERVER_ERROR,
                 Json(AbandonGameResponse {
                     success: false,
                     message: "Erreur base de données".to_string(),
                 }),
             )
         }
     }
}

/// Route POST /game/pause
async fn pause_game_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<PauseGameRequest>,
) -> impl IntoResponse {
    // Auth header
    let token = match headers.get("Authorization")
        .and_then(|h: &HeaderValue| h.to_str().ok())
        .and_then(|h: &str| h.strip_prefix("Bearer ")) {
        Some(t) => t,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(GameActionResponse {
                    success: false,
                    message: "Token manquant".to_string(),
                }),
            );
        }
    };

    // verify token
    if verify_token_and_get_user_id(&state.db, token).await.is_err() {
        return (
            StatusCode::UNAUTHORIZED,
            Json(GameActionResponse {
                success: false,
                message: "Token invalide".to_string(),
            }),
        );
    }

    // update is_paused column (tinyint)
    let paused_val: i32 = if payload.paused { 1 } else { 0 };
    let res = sqlx::query(
        r#"
        UPDATE games SET
            is_paused = ?,
            updated_at = NOW()
        WHERE id = ?
        "#,
    )
    .bind(paused_val)
    .bind(payload.game_id)
    .execute(state.db.as_ref())
    .await;

    match res {
        Ok(_) => (
            StatusCode::OK,
            Json(GameActionResponse {
                success: true,
                message: if payload.paused { "Partie mise en pause".into() } else { "Partie reprise".into() },
            }),
        ),
        Err(e) => {
            eprintln!("DB error on pause: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(GameActionResponse {
                    success: false,
                    message: "Erreur base de données".into(),
                }),
            )
        }
    }
}
