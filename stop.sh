#!/bin/bash

# Script d'arrêt propre
echo "🛑 [STOP] Arrêt de LIDEM Royale..."

# Tuer le serveur et le client
pkill -f "cargo run" 2>/dev/null || true
pkill -f "lidem-server" 2>/dev/null || true
pkill -f "lidem_royal" 2>/dev/null || true

# Arrêter Docker Compose (MariaDB)
echo "🐳 [STOP] Arrêt de MariaDB..."
docker-compose down

echo "✅ [STOP] Tous les services arrêtés"