# Consulta de precios

Aplicación local para consultar y mantener el catálogo de un negocio familiar. Los datos se guardan en archivos JSON en el computador; no requiere una base de datos. Una vez instalada, puede usarse sin conexión a internet.

## Funciones

- Consultar productos escaneando el código de barras o buscándolo manualmente.
- Crear y actualizar productos con o sin código de barras; organizarlos con etiquetas.
- Usar la cámara en modo espejo. Al cambiar al catálogo, el lector se cierra y libera la cámara.
- Descargar respaldos y restaurar el catálogo desde un archivo.

## Instalar en Windows

El repositorio no incluye un instalador ya generado. Hay que compilarlo en Windows y luego ejecutar el instalador creado:

1. En un computador Windows de 64 bits, instala:
   - Node.js LTS (incluye npm).
   - Rust para MSVC y las herramientas de compilación de C++ de Visual Studio (MSVC y Windows SDK).
   - Inno Setup 6.
2. Abre Símbolo del sistema y entra a la carpeta del proyecto. Por ejemplo:

   ```bat
   cd /d C:\ruta\consultaTuPrecio
   ```

3. Ejecuta:

   ```bat
   install-windows.bat
   ```

   Este script ejecuta la compilación, genera el instalador y luego lo abre. Sigue los pasos de la ventana del instalador. Al terminar, la aplicación se inicia y queda disponible desde el menú Inicio; también puedes elegir crear un acceso directo en el escritorio.

La compilación requiere conexión a internet para descargar dependencias si no están en caché. Si solo quieres generar el instalador sin instalarlo en ese computador, ejecuta `build-windows.bat`; el archivo generado queda en `installer\output\ConsultaDePrecios-Setup.exe`. **`build-windows.bat` compila y empaqueta: por sí solo no instala la aplicación.**

El computador donde se use la aplicación no necesita Node.js ni Rust. La interfaz se abre en el navegador predeterminado y solo escucha en `127.0.0.1`, así que no está disponible para otros equipos de la red. La cámara requiere permiso del navegador; si no está disponible, se puede escribir el código de barras manualmente. Cierra la ventana de consola de la aplicación para detenerla.

Para actualizar una instalación, ejecuta el nuevo `ConsultaDePrecios-Setup.exe` y sigue el instalador. Los datos del catálogo se conservan.

## Datos y respaldos

En Windows, los productos, las etiquetas y las copias automáticas se guardan en `%LOCALAPPDATA%\ConsultaTuPrecio`. Las copias automáticas conservan hasta 20 versiones en ese computador y se mantienen al desinstalar la aplicación.

Descarga periódicamente una copia desde el catálogo y guárdala en otro dispositivo para proteger los datos si el computador falla. Para recuperar información, usa **Restaurar desde archivo** en el catálogo. Si el archivo principal falta o está dañado, la aplicación muestra un error en lugar de iniciar con un catálogo vacío.

## Desarrollo

Los siguientes pasos son para ejecutar el proyecto desde el código fuente; no instalan la aplicación para uso diario. Se necesitan Node.js con npm y Rust/Cargo. La primera ejecución puede necesitar internet para descargar dependencias.

- Windows: ejecuta `start-dev.bat`.
- macOS o Linux: desde la carpeta del proyecto, ejecuta `./start-dev.sh`.

Abre la interfaz en `http://127.0.0.1:5173`; el backend de Rust usa `http://127.0.0.1:8080`. En desarrollo, los datos se guardan en los archivos JSON de la carpeta del proyecto. Ejecuta el script una sola vez; si una instancia ya está activa, el script puede abrirla de nuevo. La configuración de puertos impide que Vite se cambie silenciosamente a otro puerto.

Los scripts de instalación del instalador están destinados a Windows x64. En macOS y Linux se puede usar el modo de desarrollo, pero `build-windows.bat` no genera un instalador para esos sistemas.
