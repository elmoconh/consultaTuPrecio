@echo off
setlocal
set "ROOT_DIR=%~dp0"

call "%ROOT_DIR%build-windows.bat"
if errorlevel 1 exit /b 1

set "INSTALLER=%ROOT_DIR%installer\output\ConsultaDePrecios-Setup.exe"
if not exist "%INSTALLER%" (
  echo No se encontro el instalador generado: "%INSTALLER%"
  exit /b 1
)

echo Abriendo el instalador...
start "" /wait "%INSTALLER%"
if errorlevel 1 (
  echo No se pudo ejecutar el instalador.
  exit /b 1
)
