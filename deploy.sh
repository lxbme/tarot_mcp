#!/usr/bin/env bash
set -euo pipefail

IMAGE="ghcr.io/lxbme/tarot-mcp:latest"
COMPOSE_FILE="docker-compose.prod.yml"

echo "==> Pulling latest image: $IMAGE"
docker pull "$IMAGE"

echo "==> Stopping existing container (if any)"
docker compose -f "$COMPOSE_FILE" down --remove-orphans 2>/dev/null || true

echo "==> Starting service"
docker compose -f "$COMPOSE_FILE" up -d

echo "==> Done. Service running on port 3000."
docker compose -f "$COMPOSE_FILE" ps
