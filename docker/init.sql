-- Script d'initialisation de la base de données MariaDB pour Lidem Royale
-- Ce script est exécuté automatiquement au premier démarrage du container

USE lidem_game;

-- Table des utilisateurs
CREATE TABLE IF NOT EXISTS users (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    username VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    icon_url VARCHAR(500),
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

-- Index pour optimiser les recherches
CREATE INDEX idx_users_trophies ON users(trophies DESC);

-- Insertion de données de test (optionnel, commenter en production)
-- INSERT INTO users (username, password_hash, trophies, level, cooks)
-- VALUES ('testuser', '$2b$12$example_hash', 1000, 5, 500);
