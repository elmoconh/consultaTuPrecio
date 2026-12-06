@echo off
setlocal
set ROOT_DIR=%~dp0
set "CONSULTA_PRECIOS_DATA_DIR=%ROOT_DIR%"

curl --silent --fail http://127.0.0.1:8080/api/estado 2>nul | findstr /C:"consulta-precios" >nul
if not errorlevel 1 (
  curl --silent --fail http://127.0.0.1:5173/ 2>nul | findstr /C:"<title>Consulta de precios</title>" >nul
  if not errorlevel 1 (
    echo La aplicacion ya esta abierta. Reutilizando la instancia existente.
    start "" "http://127.0.0.1:5173"
  ) else (
    echo La aplicacion ya esta abierta. Reutilizando la instancia existente.
    start "" "http://127.0.0.1:8080"
  )
  exit /b 0
)

pushd "%ROOT_DIR%frontend"
echo [1/2] Iniciando frontend...
if not exist "node_modules" (
  echo Instalando dependencias del frontend (solo la primera vez)...
  call npm install
)
start "Frontend" cmd /k "npm run dev -- --host 127.0.0.1"
popd

pushd "%ROOT_DIR%backend"
echo [2/2] Iniciando backend...
start "Backend" cmd /k "cargo run"
popd

echo.
echo Servicios iniciados.
echo Frontend: http://localhost:5173
echo Backend: http://localhost:8080
echo Esperando unos segundos para abrir la aplicación...
timeout /t 8 /nobreak >nul
start "" "http://localhost:5173"
pause
