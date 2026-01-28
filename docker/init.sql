-- Script d'initialisation de la base de données MariaDB pour Lidem Royale
-- Ce script est exécuté automatiquement au premier démarrage du container

CREATE DATABASE IF NOT EXISTS lidem_game
    DEFAULT CHARACTER SET utf8mb4
    DEFAULT COLLATE utf8mb4_unicode_ci;

USE lidem_game;

-- Table des utilisateurs
CREATE TABLE IF NOT EXISTS users (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    username VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    icon_url VARCHAR(500) DEFAULT '/download_avatar/soldat.png',
    trophies INT DEFAULT 0,
    best_trophies INT DEFAULT 0,
    level INT DEFAULT 1,
    cooks INT DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_username (username)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Table des sessions (pour l'authentification)
CREATE TABLE IF NOT EXISTS sessions (
    token VARCHAR(255) PRIMARY KEY,
    user_id BIGINT NOT NULL,
    username VARCHAR(255) NOT NULL,
    expires_at TIMESTAMP NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id),
    INDEX idx_expires_at (expires_at)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Index pour optimiser les recherches (idempotent)
DROP INDEX IF EXISTS idx_users_trophies ON users;
CREATE INDEX idx_users_trophies ON users(trophies DESC);

-- Table des arènes
CREATE TABLE IF NOT EXISTS arenas (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    required_trophies INT NOT NULL,
    icon_path VARCHAR(500),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_required_trophies (required_trophies)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Table des cartes
CREATE TABLE IF NOT EXISTS cards (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    label VARCHAR(255) NOT NULL,
    max_level INT NOT NULL,
    `range` FLOAT,
    damage INT,
    health INT,
    level INT DEFAULT 1,
    movement_speed FLOAT,
    attack_speed FLOAT,
    elixir_cost INT NOT NULL,
    life_time FLOAT,
    radius FLOAT,
    `type` VARCHAR(50) NOT NULL,
    rarity VARCHAR(50) NOT NULL,
    icon_path VARCHAR(500),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_type (`type`),
    INDEX idx_rarity (rarity)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Table des decks
CREATE TABLE IF NOT EXISTS decks (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    user_id BIGINT NOT NULL,
    label VARCHAR(255) NOT NULL,
    is_active BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id),
    INDEX idx_is_active (is_active)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Table de relation: User possède Cards (relation possède)
CREATE TABLE IF NOT EXISTS user_cards (
    user_id BIGINT NOT NULL,
    card_id BIGINT NOT NULL,
    card_level INT DEFAULT 1,
    quantity INT DEFAULT 1,
    acquired_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (user_id, card_id),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (card_id) REFERENCES cards(id) ON DELETE CASCADE,
    INDEX idx_user_id (user_id),
    INDEX idx_card_id (card_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Table de relation: Deck contient Cards (relation Contient - 6 cartes par deck)
CREATE TABLE IF NOT EXISTS deck_cards (
    deck_id BIGINT NOT NULL,
    card_id BIGINT NOT NULL,
    position INT NOT NULL CHECK (position BETWEEN 1 AND 6),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (deck_id, card_id),
    UNIQUE KEY unique_deck_position (deck_id, position),
    FOREIGN KEY (deck_id) REFERENCES decks(id) ON DELETE CASCADE,
    FOREIGN KEY (card_id) REFERENCES cards(id) ON DELETE CASCADE,
    INDEX idx_deck_id (deck_id),
    INDEX idx_card_id (card_id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- Insertion de données de test (optionnel, commenter en production)
-- INSERT INTO users (username, password_hash, trophies, level, cooks)
-- VALUES ('testuser', '$2b$12$example_hash', 1000, 5, 500);

-- Table des parties/matchs
CREATE TABLE IF NOT EXISTS games (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    user_id BIGINT NOT NULL,
    opponent_id BIGINT,  -- NULL for practice/AI matches
    arena_id BIGINT NOT NULL,
    user_deck_id BIGINT,
    opponent_deck_id BIGINT,
    status ENUM('pending', 'in_progress', 'completed', 'abandoned') NOT NULL DEFAULT 'pending',
    is_paused BOOLEAN DEFAULT FALSE,   -- NOUVEAU : gère la pause
    winner_id BIGINT,  -- NULL for draw or incomplete match
    user_crowns TINYINT DEFAULT 0,
    opponent_crowns TINYINT DEFAULT 0,
    user_trophies_change INT DEFAULT 0,
    opponent_trophies_change INT DEFAULT 0,
    duration_seconds INT,
    replay_data TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (opponent_id) REFERENCES users(id) ON DELETE SET NULL,
    FOREIGN KEY (arena_id) REFERENCES arenas(id) ON DELETE RESTRICT,
    FOREIGN KEY (user_deck_id) REFERENCES decks(id) ON DELETE SET NULL,
    FOREIGN KEY (opponent_deck_id) REFERENCES decks(id) ON DELETE SET NULL,
    INDEX idx_user_id (user_id),
    INDEX idx_opponent_id (opponent_id),
    INDEX idx_status (status),
    INDEX idx_created_at (created_at DESC)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path) VALUES ('Soldat', 14, 6.0, 218, 720, 1, 1.0, 1.0, 4, NULL, NULL, 'Troop', 'Rare', 'characters/SOLDAT');

-- Table des paramètres utilisateur (audio, etc.)
CREATE TABLE IF NOT EXISTS user_settings (
    user_id BIGINT PRIMARY KEY,
    music_volume FLOAT DEFAULT 0.5,
    sfx_volume FLOAT DEFAULT 0.5,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
