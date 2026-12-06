# Consulta de precios

Aplicación local para consultar y mantener el catálogo de un negocio familiar. Funciona en un solo computador y no necesita una base de datos ni conexión a internet.

## Funciones

- Consultar productos escaneando el código de barras o buscándolo manualmente.
- Crear y actualizar productos con o sin código de barras; organizarlos con etiquetas.
- Usar la cámara en modo espejo. Al cambiar al catálogo, el lector se cierra y libera la cámara.
- Descargar respaldos y restaurar el catálogo desde un archivo.

## Instalar y usar en el computador del local

Ejecuta `ConsultaDePrecios-Setup.exe` y abre la aplicación desde el acceso directo creado por el instalador. No requiere instalar Node.js, npm ni Rust en el computador del local. La aplicación abre el navegador y solo escucha en `127.0.0.1`; no queda disponible para otros equipos de la red. Si vuelves a abrir el acceso directo mientras ya está funcionando, se reutiliza la instancia abierta en vez de iniciar otro servidor. Para detenerla, cierra la ventana de servidor que se abre junto al navegador.

La cámara requiere permiso del navegador. Si no está disponible, se puede escribir el código de barras manualmente.

## Datos y respaldos

En Windows, los productos, las etiquetas y las copias automáticas se guardan en `%LOCALAPPDATA%\ConsultaTuPrecio`. Las copias automáticas conservan hasta 20 versiones en ese computador. El instalador mantiene esta carpeta al actualizar o desinstalar la aplicación.

Descarga periódicamente una copia desde el catálogo y guárdala en otro dispositivo para proteger los datos si el computador falla. Para recuperar información, usa **Restaurar desde archivo** en el catálogo. Si el archivo principal falta o está dañado, la aplicación muestra un error en lugar de iniciar con un catálogo vacío.

## Generar el instalador para Windows

En un computador Windows de 64 bits instala Rust con las herramientas de compilación C++ de Visual Studio, Node.js con npm e Inno Setup 6. Ejecuta `build-windows.bat` desde el repositorio. El instalador se genera en `installer\output`.

El instalador incluye el servidor Rust y los archivos web compilados, por lo que el computador del local no necesita Node.js ni Rust. Los datos se guardan fuera de la carpeta de instalación y no se reemplazan en las actualizaciones.

## Desarrollo

Para iniciar el modo de desarrollo se requieren Node.js con npm y Rust/Cargo:

- Windows: ejecuta `start-dev.bat`.
- macOS o Linux: ejecuta `./start-dev.sh`.

Estos scripts usan los archivos de datos del repositorio y detectan si la aplicación de desarrollo ya está abierta antes de iniciar servicios. El instalador, en cambio, guarda los datos del usuario en la carpeta local de Windows indicada arriba.
