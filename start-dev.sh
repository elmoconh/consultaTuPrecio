#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export CONSULTA_PRECIOS_DATA_DIR="$ROOT_DIR"

API_STATUS="$(curl --silent --fail http://127.0.0.1:8080/api/estado 2>/dev/null || true)"
if [[ "$API_STATUS" == *'"aplicacion":"consulta-precios"'* ]]; then
  FRONTEND_HTML="$(curl --silent --fail http://127.0.0.1:5173/ 2>/dev/null || true)"
  if [[ "$FRONTEND_HTML" == *'<title>Consulta de precios</title>'* ]]; then
    APP_URL="http://127.0.0.1:5173"
  else
    APP_URL="http://127.0.0.1:8080"
  fi

  echo "La aplicación ya está abierta. Reutilizando la instancia existente."
  if command -v open >/dev/null 2>&1; then
    open "$APP_URL" || echo "Abre $APP_URL en el navegador."
  elif command -v xdg-open >/dev/null 2>&1; then
    xdg-open "$APP_URL" >/dev/null 2>&1 || echo "Abre $APP_URL en el navegador."
  else
    echo "Abre $APP_URL en el navegador."
  fi
  exit 0
fi

cd "$ROOT_DIR/frontend"
echo "[1/2] Iniciando frontend..."
if [ ! -d node_modules ]; then
  echo "Instalando dependencias del frontend (solo la primera vez)..."
  npm install
fi
npm run dev -- --host 127.0.0.1 &
FRONT_PID=$!

cd "$ROOT_DIR/backend"
echo "[2/2] Iniciando backend..."
cargo run &
BACK_PID=$!

echo "Esperando que los servicios estén listos..."
SERVICIOS_LISTOS=0
for _ in {1..90}; do
  if ! kill -0 "$FRONT_PID" 2>/dev/null || ! kill -0 "$BACK_PID" 2>/dev/null; then
    break
  fi
  if curl --silent --fail http://127.0.0.1:8080/api/estado >/dev/null \
    && curl --silent --fail http://127.0.0.1:5173/ >/dev/null; then
    SERVICIOS_LISTOS=1
    break
  fi
  sleep 1
done

if [ "$SERVICIOS_LISTOS" -ne 1 ]; then
  echo "No se pudieron iniciar los servicios. Revisa que los puertos 5173 y 8080 estén libres."
  exit 1
fi

if [ "$SERVICIOS_LISTOS" -eq 1 ] && command -v open >/dev/null 2>&1; then
  open http://localhost:5173 || echo "Abre http://localhost:5173 en el navegador."
elif [ "$SERVICIOS_LISTOS" -eq 1 ] && command -v xdg-open >/dev/null 2>&1; then
  xdg-open http://localhost:5173 >/dev/null 2>&1 || echo "Abre http://localhost:5173 en el navegador."
else
  echo "Abre http://localhost:5173 en el navegador cuando los servicios estén listos."
fi

cleanup() {
  echo "\nDeteniendo procesos..."
  kill "$FRONT_PID" "$BACK_PID" 2>/dev/null || true
}

trap cleanup EXIT

wait "$FRONT_PID" "$BACK_PID"
