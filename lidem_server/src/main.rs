mod database;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::post,
    Router,
};
use database::DbPool;
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};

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
}

#[derive(Deserialize)]
struct VerifySessionRequest {
    token: String,
}

#[derive(Serialize)]
struct VerifySessionResponse {
    success: bool,
    username: Option<String>,
}

#[tokio::main]
async fn main() {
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
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/verify_session", post(verify_session))
        .layer(cors)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("✓ Serveur démarré sur http://127.0.0.1:3000");
    println!("  - POST /register        : Créer un compte");
    println!("  - POST /login           : Se connecter");
    println!("  - POST /verify_session  : Vérifier un token de session");

    axum::serve(listener, app).await.unwrap();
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
                }),
            )
        }
    };

    // Créer l'utilisateur
    match database::create_user(&state.db, &payload.username, &password_hash).await {
        Ok(user_id) => {
            println!(
                "✓ Nouvel utilisateur créé: {} (ID: {})",
                payload.username, user_id
            );

            // Créer une session
            let token = database::create_session(&state.db, user_id, &payload.username)
                .await
                .ok();

            (
                StatusCode::CREATED,
                Json(AuthResponse {
                    success: true,
                    message: "Compte créé avec succès".to_string(),
                    user_id: Some(user_id),
                    token,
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
            }),
        ),
    }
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
            }),
        );
    }

    // Récupérer l'utilisateur
    let user = match database::get_user_by_username(&state.db, &payload.username).await {
        Ok(Some(u)) => u,
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(AuthResponse {
                    success: false,
                    message: "Username ou password incorrect".to_string(),
                    user_id: None,
                    token: None,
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
                }),
            )
        }
    };

    // Vérifier le password
    let password_valid = bcrypt::verify(&payload.password, &user.password_hash).unwrap_or(false);

    if password_valid {
        println!("✓ Login réussi: {} (ID: {})", user.username, user.id);

        // Créer une session
        let token = database::create_session(&state.db, user.id, &user.username)
            .await
            .ok();

        (
            StatusCode::OK,
            Json(AuthResponse {
                success: true,
                message: "Login réussi".to_string(),
                user_id: Some(user.id),
                token,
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
            }),
        )
    }
}

/// Route POST /verify_session
async fn verify_session(
    State(state): State<AppState>,
    Json(payload): Json<VerifySessionRequest>,
) -> impl IntoResponse {
    match database::verify_session(&state.db, &payload.token).await {
        Ok(Some(username)) => (
            StatusCode::OK,
            Json(VerifySessionResponse {
                success: true,
                username: Some(username),
            }),
        ),
        _ => (
            StatusCode::UNAUTHORIZED,
            Json(VerifySessionResponse {
                success: false,
                username: None,
            }),
        ),
    }
}
