@echo off
setlocal
set "ROOT_DIR=%~dp0"

where node >nul 2>nul || (echo No se encontro Node.js. Instala Node.js y vuelve a intentarlo.& exit /b 1)
where npm >nul 2>nul || (echo No se encontro npm. Instala Node.js con npm y vuelve a intentarlo.& exit /b 1)
where cargo >nul 2>nul || (echo No se encontro Rust/Cargo. Instala Rust y vuelve a intentarlo.& exit /b 1)
set "ISCC="
where iscc >nul 2>nul && set "ISCC=iscc"
if not defined ISCC if exist "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not defined ISCC if exist "%ProgramFiles%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles%\Inno Setup 6\ISCC.exe"
if not defined ISCC (echo No se encontro Inno Setup 6 (ISCC.exe). Instala Inno Setup y vuelve a intentarlo.& exit /b 1)

pushd "%ROOT_DIR%frontend"
call npm ci
if errorlevel 1 exit /b 1
call npm run build
if errorlevel 1 exit /b 1
popd

pushd "%ROOT_DIR%backend"
call cargo build --release
if errorlevel 1 exit /b 1
popd

pushd "%ROOT_DIR%"
"%ISCC%" "%ROOT_DIR%installer\ConsultaTuPrecio.iss"
if errorlevel 1 exit /b 1
echo Instalador generado en installer\output\ConsultaDePrecios-Setup.exe
popd
