use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const SERVER_URL: &str = "http://127.0.0.1:3000";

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
}

#[derive(Serialize)]
struct VerifySessionRequest {
    token: String,
}

#[derive(Deserialize, Debug)]
pub struct VerifySessionResponse {
    pub success: bool,
    pub username: Option<String>,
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
