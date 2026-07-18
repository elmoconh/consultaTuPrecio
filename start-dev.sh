#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

cd "$ROOT_DIR/frontend"
echo "[1/2] Iniciando frontend..."
npm install
npm run dev -- --host 0.0.0.0 &
FRONT_PID=$!

cd "$ROOT_DIR/backend"
echo "[2/2] Iniciando backend..."
cargo run &
BACK_PID=$!

cleanup() {
  echo "\nDeteniendo procesos..."
  kill "$FRONT_PID" "$BACK_PID" 2>/dev/null || true
}

trap cleanup EXIT

wait "$FRONT_PID" "$BACK_PID"
