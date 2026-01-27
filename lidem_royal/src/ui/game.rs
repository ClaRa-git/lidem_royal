pub async fn pause_button(game_id: i64, token: &str, paused: bool) {
    if paused {
        println!("⏸️ Jeu mis en pause");
    } else {
        println!("▶️ Jeu repris");
    }

    match crate::client::network::pause_game(game_id, token).await {
        Ok(res) => println!("Pause/Reprise : {:?}", res),
        Err(err) => eprintln!("Failed to pause/resume game: {}", err),
    }
}

pub async fn quit_button(game_id: i64, token: &str) {
    println!("🚪 Jeu quitté (confirmation utilisateur)");

    match crate::client::network::quit_game(game_id, token).await {
        Ok(res) => println!("Quit : {:?}", res),
        Err(err) => eprintln!("Failed to quit game: {}", err),
    }
}