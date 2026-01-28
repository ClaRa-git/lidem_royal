-- Script d'insertion des cartes pour Lidem Royale
-- Exécuter après init.sql pour peupler la base avec les cartes du jeu
-- Usage: docker exec -i lidem_mariadb mysql -uroot -proot_password lidem_game < seed_cards.sql

USE lidem_game;

-- ============================================================================
-- TROOPS (Troupes)
-- ============================================================================
-- Stats de base niveau 1, le scaling se fait côté client (+10% par niveau)
-- targets: ground, air, air_ground, buildings

INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path, targets) VALUES
('Soldat', 14, 6.0, 218, 720, 1, 1.0, 1.0, 4, NULL, NULL, 'Troop', 'Rare', 'characters/SOLDAT', 'air_ground');

-- Ajouter d'autres cartes ici:
-- INSERT INTO cards (...) VALUES (...);

-- ============================================================================
-- SPELLS (Sorts)
-- ============================================================================

-- INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path, targets) VALUES
-- ('Boule de feu', 14, NULL, 325, NULL, 1, NULL, NULL, 4, NULL, 2.5, 'Spell', 'Rare', 'spells/fireball', 'air_ground');

-- ============================================================================
-- BUILDINGS (Bâtiments)
-- ============================================================================

-- INSERT INTO cards (label, max_level, `range`, damage, health, level, movement_speed, attack_speed, elixir_cost, life_time, radius, `type`, rarity, icon_path, targets) VALUES
-- ('Tour d''archer', 14, 7.5, 50, 800, 1, NULL, 1.0, 6, 40.0, NULL, 'Building', 'Rare', 'buildings/archer_tower', 'air_ground');

-- ============================================================================
-- ARENAS
-- ============================================================================

INSERT INTO arenas (name, required_trophies, icon_path) VALUES
('Arène d''entraînement', 0, 'arenas/training'),
('Arène des Gobelins', 400, 'arenas/goblin'),
('Arène des Os', 800, 'arenas/bone'),
('Arène Barbare', 1100, 'arenas/barbarian'),
('Vallée des Sorts', 1400, 'arenas/spell_valley'),
('Atelier du Constructeur', 1700, 'arenas/builder'),
('Arène Royale', 2000, 'arenas/royal');
