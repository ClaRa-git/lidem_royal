#!/bin/bash
set -e

echo "🚀 [START] Démarrage de LIDEM Royale..."

# =========================
# 0) Check port serveur
# =========================
SERVER_PORT=3000

if lsof -nP -iTCP:$SERVER_PORT -sTCP:LISTEN >/dev/null 2>&1; then
  echo "❌ [START] Le port $SERVER_PORT est déjà utilisé. Serveur déjà lancé ?"
  lsof -nP -iTCP:$SERVER_PORT -sTCP:LISTEN
  echo "👉 Ferme le process ci-dessus ou lance un stop.sh, puis relance."
  exit 1
fi

# =========================
# 1) MariaDB (ne lance que si besoin)
# =========================
if docker ps --format '{{.Names}}' | grep -qx "lidem_mariadb"; then
  echo "✅ [START] MariaDB est déjà en cours (lidem_mariadb)."
else
  echo "🐳 [START] Lancement de MariaDB..."
  docker compose up -d mariadb
fi

# =========================
# 2) Attendre MariaDB ready (healthcheck)
# =========================
echo "⏳ [START] Attente de MariaDB (healthcheck)..."
for i in {1..60}; do
  STATUS=$(docker inspect --format='{{.State.Health.Status}}' lidem_mariadb 2>/dev/null || echo "unknown")
  if [ "$STATUS" = "healthy" ]; then
    echo "✅ [START] MariaDB est prêt!"
    break
  fi
  if [ $i -eq 60 ]; then
    echo "❌ [START] Timeout MariaDB"
    docker compose logs --tail=50 mariadb
    exit 1
  fi
  sleep 1
done

echo "📋 [START] Logs d'initialisation:"
docker compose logs mariadb 2>&1 | grep -E "\[INIT\]|ready for connections" | tail -10 || true

# =========================
# 2.5) Charger les fixtures
# =========================
if [ -f "docker/fixtures.sql" ]; then
  echo "📦 [START] Vérification des fixtures..."
  
  # Toujours exécuter les migrations/créations de tables (CREATE TABLE IF NOT EXISTS)
  echo "📦 [START] Application des migrations de tables..."
  docker exec -i lidem_mariadb mariadb -u root -plidem_root_password lidem_game < docker/fixtures.sql 2>/dev/null || true
  
  # Vérifier si des cartes existent déjà dans la base de données
  CARD_COUNT=$(docker exec -i lidem_mariadb mariadb -u root -plidem_root_password lidem_game -sNe "SELECT COUNT(*) FROM cards;" 2>/dev/null || echo "0")
  
  if [ "$CARD_COUNT" -gt 0 ]; then
    echo "✅ [START] Fixtures déjà présentes ($CARD_COUNT cartes trouvées)"
  else
    echo "📦 [START] Chargement des fixtures (aucune carte trouvée)..."
    docker exec -i lidem_mariadb mariadb -u root -plidem_root_password lidem_game < docker/fixtures.sql
    if [ $? -eq 0 ]; then
      echo "✅ [START] Fixtures chargées avec succès"
    else
      echo "⚠️  [START] Erreur lors du chargement des fixtures"
    fi
  fi
else
  echo "⚠️  [START] Fichier fixtures.sql introuvable, skip"
fi

# =========================
# 3) Lancer serveur (background)
# =========================
echo "🔧 [START] Lancement du serveur..."
cd lidem_server
cargo run &
SERVER_PID=$!
cd ..

# Wait serveur HTTP (plutôt que sleep 5)
echo "⏳ [START] Attente du serveur sur http://127.0.0.1:$SERVER_PORT ..."
for i in {1..60}; do
  if curl -s "http://127.0.0.1:$SERVER_PORT" >/dev/null 2>&1; then
    echo "✅ [START] Serveur prêt."
    break
  fi
  if ! kill -0 "$SERVER_PID" >/dev/null 2>&1; then
    echo "❌ [START] Le serveur a crash. Logs ci-dessous:"
    wait "$SERVER_PID" || true
    exit 1
  fi
  if [ $i -eq 60 ]; then
    echo "❌ [START] Timeout serveur"
    exit 1
  fi
  sleep 1
done

# =========================
# 4) Lancer client
# =========================
echo "🎮 [START] Lancement du client Bevy..."
cd lidem_royal
cargo run
cd ..

# =========================
# 5) Cleanup
# =========================
echo "🧹 [START] Nettoyage..."
kill "$SERVER_PID" 2>/dev/null || true
docker compose stop

echo "✅ [START] Arrêt terminé"