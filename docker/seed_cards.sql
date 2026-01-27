-- Seed data for cards table

-- Troupes communes
INSERT INTO `cards` (`label`, `max_level`, `range`, `damage`, `health`, `level`, `movement_speed`, `attack_speed`, `elixir_cost`, `life_time`, `radius`, `type`, `rarity`, `icon_path`) 
VALUES 
('Archer', 13, 5.50, 90, 240, 1, 1.20, 1.00, 3, NULL, NULL, 'troupe', 'commune', 'cards/archer.png'),
('Chevalier', 13, 1.20, 140, 1400, 1, 1.00, 1.20, 3, NULL, NULL, 'troupe', 'commune', 'cards/chevalier.png'),
('Squelettes', 13, 1.00, 80, 85, 1, 1.50, 1.00, 1, NULL, NULL, 'troupe', 'commune', 'cards/squelettes.png'),
('Gobelins', 13, 1.20, 100, 160, 1, 1.80, 1.10, 2, NULL, NULL, 'troupe', 'commune', 'cards/gobelins.png'),
('Archers', 13, 5.00, 80, 200, 1, 1.20, 1.00, 3, NULL, NULL, 'troupe', 'commune', 'cards/archers.png'),
('Géant', 13, 1.20, 180, 3400, 1, 0.60, 1.50, 5, NULL, NULL, 'troupe', 'commune', 'cards/geant.png'),
('Mini P.E.K.K.A', 13, 1.20, 600, 1200, 1, 1.00, 1.60, 4, NULL, NULL, 'troupe', 'commune', 'cards/mini_pekka.png'),
('Barbares', 13, 1.20, 140, 600, 1, 1.00, 1.40, 5, NULL, NULL, 'troupe', 'commune', 'cards/barbares.png');

-- Troupes rares
INSERT INTO `cards` (`label`, `max_level`, `range`, `damage`, `health`, `level`, `movement_speed`, `attack_speed`, `elixir_cost`, `life_time`, `radius`, `type`, `rarity`, `icon_path`) 
VALUES 
('Valkyrie', 13, 1.20, 180, 1500, 1, 1.00, 1.50, 4, NULL, 2.00, 'troupe', 'rare', 'cards/valkyrie.png'),
('Mousquetaire', 13, 6.00, 200, 600, 1, 1.00, 1.10, 4, NULL, NULL, 'troupe', 'rare', 'cards/mousquetaire.png'),
('Sorcier', 13, 5.50, 130, 600, 1, 1.00, 1.40, 5, NULL, 2.00, 'troupe', 'rare', 'cards/sorcier.png'),
('Dragon Bébé', 13, 3.50, 120, 800, 1, 1.50, 1.60, 4, NULL, 1.50, 'troupe', 'rare', 'cards/dragon_bebe.png'),
('P.E.K.K.A', 13, 1.20, 800, 3400, 1, 0.50, 1.80, 7, NULL, NULL, 'troupe', 'rare', 'cards/pekka.png'),
('Horde de Gobelins', 13, 1.20, 100, 150, 1, 1.80, 1.10, 3, NULL, NULL, 'troupe', 'rare', 'cards/horde_gobelins.png');

-- Troupes épiques
INSERT INTO `cards` (`label`, `max_level`, `range`, `damage`, `health`, `level`, `movement_speed`, `attack_speed`, `elixir_cost`, `life_time`, `radius`, `type`, `rarity`, `icon_path`) 
VALUES 
('Prince', 11, 2.50, 350, 1600, 1, 1.50, 1.40, 5, NULL, NULL, 'troupe', 'epique', 'cards/prince.png'),
('Ballon', 11, 1.00, 600, 1200, 1, 0.80, 3.00, 5, NULL, 1.50, 'troupe', 'epique', 'cards/ballon.png'),
('Sorcière', 11, 5.50, 90, 700, 1, 1.00, 1.00, 5, NULL, NULL, 'troupe', 'epique', 'cards/sorciere.png'),
('Golem', 11, 1.20, 220, 4900, 1, 0.40, 2.50, 8, NULL, NULL, 'troupe', 'epique', 'cards/golem.png'),
('Bowler', 11, 5.00, 300, 1600, 1, 0.80, 2.50, 5, NULL, 2.50, 'troupe', 'epique', 'cards/bowler.png');

-- Troupes légendaires
INSERT INTO `cards` (`label`, `max_level`, `range`, `damage`, `health`, `level`, `movement_speed`, `attack_speed`, `elixir_cost`, `life_time`, `radius`, `type`, `rarity`, `icon_path`) 
VALUES 
('Princesse', 9, 9.00, 140, 250, 1, 1.00, 3.00, 3, NULL, 1.50, 'troupe', 'legendaire', 'cards/princesse.png'),
('Mineur', 9, 1.20, 160, 1000, 1, 1.00, 1.20, 3, NULL, NULL, 'troupe', 'legendaire', 'cards/mineur.png'),
('Bûcheron', 9, 1.20, 240, 1000, 1, 1.50, 0.70, 4, NULL, NULL, 'troupe', 'legendaire', 'cards/bucheron.png'),
('Électro-sorcier', 9, 5.00, 130, 600, 1, 1.00, 1.70, 4, NULL, 3.00, 'troupe', 'legendaire', 'cards/electro_sorcier.png');

-- Sorts
INSERT INTO `cards` (`label`, `max_level`, `range`, `damage`, `health`, `level`, `movement_speed`, `attack_speed`, `elixir_cost`, `life_time`, `radius`, `type`, `rarity`, `icon_path`) 
VALUES 
('Boule de feu', 13, NULL, 572, NULL, 1, NULL, NULL, 4, NULL, 2.50, 'sort', 'rare', 'cards/boule_feu.png'),
('Flèches', 13, NULL, 243, NULL, 1, NULL, NULL, 3, NULL, 4.00, 'sort', 'commune', 'cards/fleches.png'),
('Zap', 13, NULL, 159, NULL, 1, NULL, NULL, 2, NULL, 2.50, 'sort', 'commune', 'cards/zap.png'),
('Foudre', 13, NULL, 1050, NULL, 1, NULL, NULL, 6, 2.50, 3.50, 'sort', 'epique', 'cards/foudre.png'),
('Rage', 13, NULL, NULL, NULL, 1, NULL, NULL, 2, 8.00, 5.00, 'sort', 'epique', 'cards/rage.png'),
('Gel', 13, NULL, NULL, NULL, 1, NULL, NULL, 4, 5.00, 3.50, 'sort', 'rare', 'cards/gel.png'),
('Tornade', 11, NULL, 109, NULL, 1, NULL, NULL, 3, 2.00, 5.50, 'sort', 'epique', 'cards/tornade.png');

-- Bâtiments
INSERT INTO `cards` (`label`, `max_level`, `range`, `damage`, `health`, `level`, `movement_speed`, `attack_speed`, `elixir_cost`, `life_time`, `radius`, `type`, `rarity`, `icon_path`) 
VALUES 
('Canon', 13, 5.50, 100, 600, 1, NULL, 0.80, 3, 30.00, NULL, 'batiment', 'commune', 'cards/canon.png'),
('Tour Tesla', 13, 5.50, 120, 800, 1, NULL, 1.00, 4, 35.00, NULL, 'batiment', 'commune', 'cards/tesla.png'),
('Tour Inferno', 11, 6.00, 50, 1000, 1, NULL, 0.40, 5, 40.00, NULL, 'batiment', 'rare', 'cards/inferno.png'),
('Tombeau', 13, 3.50, NULL, 400, 1, NULL, 3.00, 3, 40.00, NULL, 'batiment', 'rare', 'cards/tombeau.png'),
('Hutte de Barbares', 13, NULL, NULL, 1100, 1, NULL, 14.00, 7, 60.00, NULL, 'batiment', 'epique', 'cards/hutte_barbares.png'),
('Four', 13, NULL, NULL, 800, 1, NULL, 14.00, 4, 50.00, NULL, 'batiment', 'rare', 'cards/four.png');
