use std::fs;
use std::path::PathBuf;

const SESSION_FILE: &str = "data/session.txt";

/// Sauvegarde le token de session localement
pub fn save_token(token: &str) -> Result<(), String> {
    // Créer le dossier data/ si nécessaire
    if let Some(parent) = PathBuf::from(SESSION_FILE).parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Erreur création dossier: {}", e))?;
    }

    fs::write(SESSION_FILE, token).map_err(|e| format!("Erreur écriture token: {}", e))?;

    Ok(())
}

/// Charge le token de session depuis le fichier local
pub fn load_token() -> Option<String> {
    fs::read_to_string(SESSION_FILE)
        .ok()
        .map(|s| s.trim().to_string())
}

/// Supprime le token de session (logout)
pub fn delete_token() -> Result<(), String> {
    if PathBuf::from(SESSION_FILE).exists() {
        fs::remove_file(SESSION_FILE).map_err(|e| format!("Erreur suppression token: {}", e))?;
    }
    Ok(())
}
