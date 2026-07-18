@echo off
setlocal
set ROOT_DIR=%~dp0

pushd "%ROOT_DIR%codigo_barras"
echo [1/2] Iniciando frontend...
call npm install
start "Frontend" cmd /k "npm run dev -- --host 0.0.0.0"
popd

pushd "%ROOT_DIR%backend"
echo [2/2] Iniciando backend...
start "Backend" cmd /k "cargo run"
popd

echo.
echo Servicios iniciados.
echo Frontend: http://localhost:5173
echo Backend: http://localhost:8080
pause
