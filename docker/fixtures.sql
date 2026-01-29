-- Fixtures pour les cartes du jeu Lidem Royale
-- Basé sur les captures d'écran fournies

USE lidem_game;

-- ============================================
-- TABLE USER_SETTINGS (créée ici pour les BDD existantes)
-- ============================================
CREATE TABLE IF NOT EXISTS user_settings (
    user_id BIGINT PRIMARY KEY,
    music_volume FLOAT DEFAULT 0.5,
    sfx_volume FLOAT DEFAULT 0.5,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

-- ============================================
-- CARTES (6 unités)
-- ============================================

-- 1. TOUR (Building - Rare) - OR: 4
INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path) 
VALUES (
    'Bomboniere',
    14,
    NULL,
    284,    -- Ranged Damage
    3112,   -- Hitpoints
    5,      -- Fire Spirit level
    0.0,    -- Pas de mouvement (bâtiment)
    0.85,   -- Hit Speed: 0.85 sec
    4,      -- OR: 4
    NULL,
    NULL,
    'Building',
    'Rare',
    'cards/bomboniere.png'
) ON DUPLICATE KEY UPDATE label=label;

-- 2. LAPIN (Combattant - Rare) - OR: 3
INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path) 
VALUES (
    'Chien ballon',
    14,
    0.5,     -- Mêlée
    55,      -- Dégâts
    535,     -- Points de vie
    1,
    2.0,     -- Vitesse: TRÈS rapide
    1.1,     -- Vitesse de frappe: 1.1s
    3,       -- OR: 3
    NULL,
    NULL,
    'Combattant',
    'Rare',
    'cards/dog.png'
) ON DUPLICATE KEY UPDATE label=label;

-- 3. PÉGASE (Troop - Legendary) - OR: 4
INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path) 
VALUES (
    'Pégase',
    14,
    3.5,     -- Range: 3.5
    192,     -- Damage: 192 (base)
    1200,    -- Health estimée (combine plusieurs valeurs)
    1,
    1.0,     -- Speed: Medium
    0.5,     -- Hit Speed: 0.5 sec
    4,       -- OR: 4
    NULL,
    NULL,
    'Troop',
    'Legendary',
    'cards/pegase.png'
) ON DUPLICATE KEY UPDATE label=label;

-- 4. CHAT (Building - Rare) - OR: 4
INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path) 
VALUES (
    'Chat',
    14,
    NULL,
    NULL,    -- Pas de dégâts directs
    831,     -- Hitpoints
    1,
    0.0,     -- Pas de mouvement (bâtiment)
    0.6,     -- Spawn Speed: 0.6 sec
    4,       -- OR: 4
    NULL,    -- Lifetime: Infinite
    NULL,
    'Building',
    'Rare',
    'cards/chat.png'
) ON DUPLICATE KEY UPDATE label=label;

-- 5. ROBOT (Troop - Epic) - OR: 7
INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path) 
VALUES (
    'Robot',
    14,
    5.0,     -- Range: Long (Melee - Long)
    315,     -- Damage: 315
    3750,    -- Hitpoints: 3750
    1,
    0.5,     -- Speed: SLOW
    1.8,     -- Hit Speed: 1.8 sec
    7,       -- OR: 7
    NULL,
    NULL,
    'Troop',
    'Epic',
    'cards/robot.png'
) ON DUPLICATE KEY UPDATE label=label;

-- 6. SOLDAT (Troop - Rare) - OR: 4
INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path) 
VALUES (
    'Soldat',
    14,
    5.0,     -- Range estimée
    218,     -- Ranged Damage: 218
    720,     -- Hitpoints: 720
    1,
    1.0,     -- Speed: Medium
    1.5,     -- Hit Speed: 1.5 sec
    4,       -- OR: 4
    NULL,
    NULL,
    'Troop',
    'Rare',
    'cards/soldat.png'
) ON DUPLICATE KEY UPDATE label=label;

INSERT INTO arenas (name, required_trophies, icon_path) VALUES
('Arène d''entraînement', 0, 'arenas/training'),
('Arène des Gobelins', 400, 'arenas/goblin'),
('Arène des Os', 800, 'arenas/bone'),
('Arène Barbare', 1100, 'arenas/barbarian'),
('Vallée des Sorts', 1400, 'arenas/spell_valley'),
('Atelier du Constructeur', 1700, 'arenas/builder'),
('Arène Royale', 2000, 'arenas/royal');