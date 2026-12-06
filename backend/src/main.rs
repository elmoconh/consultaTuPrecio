use actix_cors::Cors;
use actix_files::Files;
use actix_web::{web, App, HttpResponse, HttpServer};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
#[cfg(not(debug_assertions))]
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Producto {
    #[serde(default)]
    id: String,
    codigo: Option<String>,
    nombre: String,
    descripcion: String,
    precio: f64,
    #[serde(default)]
    etiquetas: Vec<String>,
}

struct AppState {
    productos: Mutex<Vec<Producto>>,
    etiquetas: Mutex<Vec<String>>,
    rutas: RutasDatos,
}

#[derive(Clone, Debug)]
struct RutasDatos {
    productos: PathBuf,
    etiquetas: PathBuf,
    respaldos: PathBuf,
}

impl RutasDatos {
    fn nueva(directorio: PathBuf) -> Self {
        Self {
            productos: directorio.join("data.json"),
            etiquetas: directorio.join("etiquetas.json"),
            respaldos: directorio.join("respaldos"),
        }
    }

    fn desde_entorno() -> io::Result<Self> {
        let directorio = if let Some(directorio) = env::var_os("CONSULTA_PRECIOS_DATA_DIR") {
            let directorio = PathBuf::from(directorio);
            if directorio.as_os_str().is_empty() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "CONSULTA_PRECIOS_DATA_DIR no puede estar vacío",
                ));
            }
            directorio
        } else {
            directorio_datos_usuario()?
        };

        fs::create_dir_all(&directorio)?;
        Ok(Self::nueva(directorio))
    }
}

#[derive(Deserialize)]
struct NuevaEtiqueta {
    nombre: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Respaldo {
    version: u8,
    productos: Vec<Producto>,
    etiquetas: Vec<String>,
}

// Rutas
async fn get_productos(data: web::Data<AppState>) -> HttpResponse {
    let productos = data.productos.lock().unwrap();
    HttpResponse::Ok().json(productos.clone())
}

async fn get_etiquetas(data: web::Data<AppState>) -> HttpResponse {
    let etiquetas = data.etiquetas.lock().unwrap();
    HttpResponse::Ok().json(etiquetas.clone())
}

async fn get_estado() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "aplicacion": "consulta-precios",
        "estado": "activo"
    }))
}

async fn crear_etiqueta(
    entrada: web::Json<NuevaEtiqueta>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let nombre = entrada.nombre.trim();
    if nombre.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "El nombre de la etiqueta no puede estar vacío"
        }));
    }

    let productos = data.productos.lock().unwrap();
    let mut etiquetas = data.etiquetas.lock().unwrap();
    let mut nuevas_etiquetas = etiquetas.clone();
    agregar_etiquetas_a_lista(&mut nuevas_etiquetas, [nombre.to_owned()]);
    if nuevas_etiquetas.len() == etiquetas.len() {
        return HttpResponse::Ok().json(etiquetas.clone());
    }

    if let Err(error) = crear_respaldo_automatico(&data.rutas, &productos, &etiquetas) {
        eprintln!("Error al crear respaldo antes de guardar etiqueta: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo crear una copia de seguridad"
        }));
    }

    ordenar_etiquetas(&mut nuevas_etiquetas);
    if let Err(error) = guardar_etiquetas(&data.rutas, &nuevas_etiquetas) {
        eprintln!("Error al guardar etiquetas: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo guardar la etiqueta"
        }));
    }

    *etiquetas = nuevas_etiquetas;
    HttpResponse::Created().json(etiquetas.clone())
}

async fn descargar_respaldo(data: web::Data<AppState>) -> HttpResponse {
    let productos = data.productos.lock().unwrap();
    let etiquetas = data.etiquetas.lock().unwrap();
    HttpResponse::Ok().json(Respaldo {
        version: 1,
        productos: productos.clone(),
        etiquetas: etiquetas.clone(),
    })
}

async fn restaurar_respaldo(
    respaldo: web::Json<Respaldo>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let respaldo = match validar_respaldo(respaldo.into_inner()) {
        Ok(respaldo) => respaldo,
        Err(mensaje) => {
            return HttpResponse::BadRequest().json(serde_json::json!({ "error": mensaje }));
        }
    };

    let mut productos = data.productos.lock().unwrap();
    let mut etiquetas = data.etiquetas.lock().unwrap();
    if let Err(error) = crear_respaldo_automatico(&data.rutas, &productos, &etiquetas) {
        eprintln!("Error al crear respaldo antes de restaurar: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo crear una copia de seguridad antes de restaurar"
        }));
    }

    if let Err(error) = guardar_productos(&data.rutas, &respaldo.productos) {
        eprintln!("Error al guardar productos restaurados: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudieron guardar los productos del respaldo"
        }));
    }
    if let Err(error) = guardar_etiquetas(&data.rutas, &respaldo.etiquetas) {
        eprintln!("Error al guardar etiquetas restauradas: {error}");
        if let Err(error_reversion) = guardar_productos(&data.rutas, &productos) {
            eprintln!("Error al revertir los productos restaurados: {error_reversion}");
        }
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudieron guardar las etiquetas del respaldo"
        }));
    }

    *productos = respaldo.productos;
    *etiquetas = respaldo.etiquetas;
    HttpResponse::Ok().json(serde_json::json!({ "mensaje": "Respaldo restaurado" }))
}

async fn agregar_producto(
    producto: web::Json<Producto>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let mut productos = data.productos.lock().unwrap();

    let mut producto = producto.into_inner();
    if let Err(mensaje) = normalizar_y_validar_producto(&mut producto) {
        return HttpResponse::BadRequest().json(serde_json::json!({ "error": mensaje }));
    }

    if producto.codigo.as_ref().is_some_and(|codigo| {
        productos
            .iter()
            .any(|existente| existente.codigo.as_ref() == Some(codigo))
    }) {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "El código ya existe"
        }));
    }

    producto.id = producto.codigo.clone().unwrap_or_else(generar_id_producto);
    if productos
        .iter()
        .any(|existente| existente.id == producto.id)
    {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "El producto ya existe"
        }));
    }

    let etiquetas = data.etiquetas.lock().unwrap();
    if let Err(error) = crear_respaldo_automatico(&data.rutas, &productos, &etiquetas) {
        eprintln!("Error al crear respaldo antes de agregar producto: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo crear una copia de seguridad"
        }));
    }
    drop(etiquetas);

    if let Err(error) = sincronizar_etiquetas(&data, &producto.etiquetas) {
        eprintln!("Error al actualizar el catálogo de etiquetas: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudieron guardar las etiquetas del producto"
        }));
    }

    let mut nuevos_productos = productos.clone();
    nuevos_productos.push(producto);
    if let Err(error) = guardar_productos(&data.rutas, &nuevos_productos) {
        eprintln!("Error al guardar producto: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo guardar el producto"
        }));
    }
    *productos = nuevos_productos;
    HttpResponse::Created().json(productos.clone())
}

async fn actualizar_producto(
    id: web::Path<String>,
    producto: web::Json<Producto>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let id = id.into_inner();
    let mut productos = data.productos.lock().unwrap();

    let Some(index) = productos.iter().position(|p| p.id == id) else {
        return HttpResponse::NotFound().json(serde_json::json!({
            "error": "Producto no encontrado"
        }));
    };

    let mut producto = producto.into_inner();
    if let Err(mensaje) = normalizar_y_validar_producto(&mut producto) {
        return HttpResponse::BadRequest().json(serde_json::json!({ "error": mensaje }));
    }
    if producto.codigo.as_ref().is_some_and(|codigo| {
        productos
            .iter()
            .enumerate()
            .any(|(i, existente)| i != index && existente.codigo.as_ref() == Some(codigo))
    }) {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "El código ya existe"
        }));
    }

    producto.id = id;
    let etiquetas = data.etiquetas.lock().unwrap();
    if let Err(error) = crear_respaldo_automatico(&data.rutas, &productos, &etiquetas) {
        eprintln!("Error al crear respaldo antes de actualizar producto: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo crear una copia de seguridad"
        }));
    }
    drop(etiquetas);

    if let Err(error) = sincronizar_etiquetas(&data, &producto.etiquetas) {
        eprintln!("Error al actualizar el catálogo de etiquetas: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudieron guardar las etiquetas del producto"
        }));
    }

    let mut nuevos_productos = productos.clone();
    nuevos_productos[index] = producto;
    if let Err(error) = guardar_productos(&data.rutas, &nuevos_productos) {
        eprintln!("Error al actualizar producto: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo actualizar el producto"
        }));
    }
    *productos = nuevos_productos;
    HttpResponse::Ok().json(productos.clone())
}

async fn eliminar_producto(id: web::Path<String>, data: web::Data<AppState>) -> HttpResponse {
    let id = id.into_inner();
    let mut productos = data.productos.lock().unwrap();

    let Some(index) = productos.iter().position(|p| p.id == id) else {
        return HttpResponse::NotFound().json(serde_json::json!({
            "error": "Producto no encontrado"
        }));
    };

    let etiquetas = data.etiquetas.lock().unwrap();
    if let Err(error) = crear_respaldo_automatico(&data.rutas, &productos, &etiquetas) {
        eprintln!("Error al crear respaldo antes de eliminar producto: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo crear una copia de seguridad"
        }));
    }
    drop(etiquetas);

    let mut nuevos_productos = productos.clone();
    nuevos_productos.remove(index);
    if let Err(error) = guardar_productos(&data.rutas, &nuevos_productos) {
        eprintln!("Error al eliminar producto: {error}");
        return HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "No se pudo eliminar el producto"
        }));
    }
    *productos = nuevos_productos;
    HttpResponse::Ok().json(productos.clone())
}

// Funciones de utilidad
fn cargar_productos(rutas: &RutasDatos) -> io::Result<Vec<Producto>> {
    let contenido = fs::read_to_string(&rutas.productos).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("No se pudo leer {}: {error}", rutas.productos.display()),
        )
    })?;
    let mut productos = serde_json::from_str::<Vec<Producto>>(&contenido).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "El archivo {} no contiene un catálogo JSON válido: {error}",
                rutas.productos.display()
            ),
        )
    })?;

    for producto in &mut productos {
        if producto.id.is_empty() {
            producto.id = producto.codigo.clone().unwrap_or_else(generar_id_producto);
        }
        normalizar_codigo(producto);
    }

    Ok(productos)
}

fn normalizar_codigo(producto: &mut Producto) {
    producto.codigo = producto
        .codigo
        .take()
        .map(|codigo| codigo.trim().to_owned())
        .filter(|codigo| !codigo.is_empty());
}

fn normalizar_etiquetas(etiquetas: &mut Vec<String>) {
    let mut normalizadas = Vec::new();
    agregar_etiquetas_a_lista(&mut normalizadas, etiquetas.iter().cloned());
    *etiquetas = normalizadas;
}

fn agregar_etiquetas_a_lista(
    etiquetas: &mut Vec<String>,
    nuevas: impl IntoIterator<Item = String>,
) {
    for nombre in nuevas {
        let nombre = nombre.trim();
        if !nombre.is_empty()
            && !etiquetas
                .iter()
                .any(|etiqueta| etiqueta.to_lowercase() == nombre.to_lowercase())
        {
            etiquetas.push(nombre.to_owned());
        }
    }
}

fn normalizar_lista_etiquetas(etiquetas: &mut Vec<String>) {
    let existentes = std::mem::take(etiquetas);
    agregar_etiquetas_a_lista(etiquetas, existentes);
    ordenar_etiquetas(etiquetas);
}

fn ordenar_etiquetas(etiquetas: &mut [String]) {
    etiquetas.sort_by_key(|etiqueta| etiqueta.to_lowercase());
}

fn sincronizar_etiquetas(data: &AppState, nuevas: &[String]) -> io::Result<()> {
    let mut etiquetas = data.etiquetas.lock().unwrap();
    let mut actualizadas = etiquetas.clone();
    agregar_etiquetas_a_lista(&mut actualizadas, nuevas.iter().cloned());
    if actualizadas.len() == etiquetas.len() {
        return Ok(());
    }

    ordenar_etiquetas(&mut actualizadas);
    guardar_etiquetas(&data.rutas, &actualizadas)?;
    *etiquetas = actualizadas;
    Ok(())
}

fn validar_respaldo(mut respaldo: Respaldo) -> Result<Respaldo, String> {
    if respaldo.version != 1 {
        return Err("La versión del respaldo no es compatible".to_owned());
    }

    let mut ids = HashSet::new();
    let mut codigos = HashSet::new();
    for producto in &mut respaldo.productos {
        normalizar_y_validar_producto(producto)?;

        if producto.id.trim().is_empty() {
            producto.id = producto.codigo.clone().unwrap_or_else(generar_id_producto);
        }
        if !ids.insert(producto.id.clone()) {
            return Err("El respaldo contiene identificadores repetidos".to_owned());
        }
        if let Some(codigo) = &producto.codigo {
            if !codigos.insert(codigo.clone()) {
                return Err("El respaldo contiene códigos de barras repetidos".to_owned());
            }
        }
    }

    normalizar_lista_etiquetas(&mut respaldo.etiquetas);
    agregar_etiquetas_a_lista(
        &mut respaldo.etiquetas,
        respaldo
            .productos
            .iter()
            .flat_map(|producto| producto.etiquetas.iter().cloned()),
    );
    ordenar_etiquetas(&mut respaldo.etiquetas);
    Ok(respaldo)
}

fn normalizar_y_validar_producto(producto: &mut Producto) -> Result<(), String> {
    producto.nombre = producto.nombre.trim().to_owned();
    producto.descripcion = producto.descripcion.trim().to_owned();
    normalizar_codigo(producto);
    normalizar_etiquetas(&mut producto.etiquetas);

    if producto.nombre.is_empty() || producto.descripcion.is_empty() {
        return Err("El nombre y la descripción son obligatorios".to_owned());
    }
    if !producto.precio.is_finite() || producto.precio < 0.0 {
        return Err("El precio debe ser un número igual o mayor que cero".to_owned());
    }

    Ok(())
}

fn crear_respaldo_automatico(
    rutas: &RutasDatos,
    productos: &[Producto],
    etiquetas: &[String],
) -> io::Result<()> {
    fs::create_dir_all(&rutas.respaldos)?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?
        .as_nanos();
    let ruta = rutas.respaldos.join(format!("respaldo-{timestamp}.json"));
    let respaldo = Respaldo {
        version: 1,
        productos: productos.to_vec(),
        etiquetas: etiquetas.to_vec(),
    };
    let contenido = serde_json::to_string_pretty(&respaldo)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    escribir_atomico(&ruta, contenido.as_bytes())?;

    let mut archivos = fs::read_dir(&rutas.respaldos)?
        .map(|entrada| entrada.map(|entrada| entrada.path()))
        .collect::<Result<Vec<PathBuf>, io::Error>>()?;
    archivos.retain(|ruta| {
        ruta.file_name()
            .and_then(|nombre| nombre.to_str())
            .is_some_and(|nombre| nombre.starts_with("respaldo-") && nombre.ends_with(".json"))
    });
    archivos.sort();
    let cantidad_a_eliminar = archivos.len().saturating_sub(20);
    for archivo in archivos.into_iter().take(cantidad_a_eliminar) {
        fs::remove_file(archivo)?;
    }

    Ok(())
}

fn cargar_etiquetas(rutas: &RutasDatos, productos: &[Producto]) -> io::Result<Vec<String>> {
    let contenido = fs::read_to_string(&rutas.etiquetas).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("No se pudo leer {}: {error}", rutas.etiquetas.display()),
        )
    })?;
    let mut etiquetas = serde_json::from_str::<Vec<String>>(&contenido).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "El archivo {} no contiene etiquetas JSON válidas: {error}",
                rutas.etiquetas.display()
            ),
        )
    })?;

    normalizar_lista_etiquetas(&mut etiquetas);
    agregar_etiquetas_a_lista(
        &mut etiquetas,
        productos
            .iter()
            .flat_map(|producto| producto.etiquetas.iter().cloned()),
    );
    ordenar_etiquetas(&mut etiquetas);
    guardar_etiquetas(rutas, &etiquetas)?;
    Ok(etiquetas)
}

fn guardar_etiquetas(rutas: &RutasDatos, etiquetas: &[String]) -> io::Result<()> {
    let contenido = serde_json::to_string_pretty(etiquetas)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    escribir_atomico(&rutas.etiquetas, contenido.as_bytes())
}

fn generar_id_producto() -> String {
    static SIGUIENTE_ID: AtomicU64 = AtomicU64::new(0);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("el reloj del sistema debe estar después de UNIX epoch")
        .as_nanos();
    let secuencia = SIGUIENTE_ID.fetch_add(1, Ordering::Relaxed);
    format!("producto-{timestamp}-{secuencia}")
}

fn guardar_productos(rutas: &RutasDatos, productos: &[Producto]) -> io::Result<()> {
    let json = serde_json::to_string_pretty(productos)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    escribir_atomico(&rutas.productos, json.as_bytes())
}

fn escribir_atomico(ruta: &Path, contenido: &[u8]) -> io::Result<()> {
    let directorio = ruta.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "La ruta del archivo no tiene directorio padre",
        )
    })?;
    let nombre = ruta
        .file_name()
        .and_then(|nombre| nombre.to_str())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "La ruta del archivo no tiene un nombre válido",
            )
        })?;

    let (ruta_temporal, mut archivo) = loop {
        let secuencia = TEMP_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let ruta_temporal = directorio.join(format!(
            ".{nombre}.{}.{}.tmp",
            std::process::id(),
            secuencia
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&ruta_temporal)
        {
            Ok(archivo) => break (ruta_temporal, archivo),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };

    let resultado_escritura = archivo
        .write_all(contenido)
        .and_then(|_| archivo.sync_all());
    drop(archivo);

    if let Err(error) = resultado_escritura {
        if let Err(error_limpieza) = fs::remove_file(&ruta_temporal) {
            eprintln!(
                "No se pudo limpiar el archivo temporal {}: {error_limpieza}",
                ruta_temporal.display()
            );
        }
        return Err(error);
    }

    if let Err(error) = fs::rename(&ruta_temporal, ruta) {
        if let Err(error_limpieza) = fs::remove_file(&ruta_temporal) {
            eprintln!(
                "No se pudo limpiar el archivo temporal {}: {error_limpieza}",
                ruta_temporal.display()
            );
        }
        return Err(error);
    }

    Ok(())
}

fn directorio_datos_usuario() -> io::Result<PathBuf> {
    #[cfg(windows)]
    {
        return env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|directorio| directorio.join("ConsultaTuPrecio"))
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "No se encontró la carpeta LOCALAPPDATA de Windows",
                )
            });
    }

    #[cfg(target_os = "macos")]
    {
        return env::var_os("HOME")
            .map(PathBuf::from)
            .map(|directorio| {
                directorio
                    .join("Library")
                    .join("Application Support")
                    .join("ConsultaTuPrecio")
            })
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "No se encontró la carpeta HOME")
            });
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        if let Some(directorio) = env::var_os("XDG_DATA_HOME") {
            return Ok(PathBuf::from(directorio).join("consulta-tu-precio"));
        }

        env::var_os("HOME")
            .map(PathBuf::from)
            .map(|directorio| {
                directorio
                    .join(".local")
                    .join("share")
                    .join("consulta-tu-precio")
            })
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "No se encontró una carpeta de datos del usuario",
                )
            })
    }
}

fn directorio_web() -> io::Result<PathBuf> {
    if let Some(directorio) = env::var_os("CONSULTA_PRECIOS_WEB_DIR") {
        return Ok(PathBuf::from(directorio));
    }

    env::current_exe()?
        .parent()
        .map(|directorio| directorio.join("web"))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "No se pudo resolver el directorio de instalación",
            )
        })
}

fn adquirir_bloqueo_instancia(ruta: &Path) -> io::Result<Option<File>> {
    let archivo = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .open(ruta)?;

    match archivo.try_lock_exclusive() {
        Ok(()) => Ok(Some(archivo)),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
        Err(error) => Err(error),
    }
}

fn adquirir_instancia_unica() -> io::Result<Option<File>> {
    let directorio = directorio_datos_usuario()?;
    fs::create_dir_all(&directorio)?;
    adquirir_bloqueo_instancia(&directorio.join(".consulta-precios.lock"))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let Some(bloqueo_instancia) = adquirir_instancia_unica()? else {
        println!("La aplicación ya está abierta; abriré la ventana existente.");
        #[cfg(not(debug_assertions))]
        if let Err(error) = abrir_navegador("http://127.0.0.1:8080") {
            eprintln!("No se pudo abrir el navegador: {error}");
            eprintln!("Abre http://127.0.0.1:8080 manualmente.");
        }
        return Ok(());
    };

    let rutas = RutasDatos::desde_entorno()?;
    let mut productos = cargar_productos(&rutas)?;
    for producto in &mut productos {
        normalizar_etiquetas(&mut producto.etiquetas);
    }
    let etiquetas = cargar_etiquetas(&rutas, &productos)?;
    let directorio_web = directorio_web()?;
    if !cfg!(debug_assertions) && !directorio_web.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "No se encontró la interfaz web en {}",
                directorio_web.display()
            ),
        ));
    }

    let app_state = web::Data::new(AppState {
        productos: Mutex::new(productos),
        etiquetas: Mutex::new(etiquetas),
        rutas,
    });

    println!("🚀 Consulta de precios disponible en http://127.0.0.1:8080");

    let server = HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin("http://localhost:5173")
            .allowed_origin("http://127.0.0.1:5173")
            .allow_any_method()
            .allow_any_header();

        let app = App::new()
            .app_data(app_state.clone())
            .wrap(cors)
            .route("/api/productos", web::get().to(get_productos))
            .route("/api/productos", web::post().to(agregar_producto))
            .route("/api/estado", web::get().to(get_estado))
            .route("/api/productos/{id}", web::put().to(actualizar_producto))
            .route("/api/productos/{id}", web::delete().to(eliminar_producto))
            .route("/api/etiquetas", web::get().to(get_etiquetas))
            .route("/api/etiquetas", web::post().to(crear_etiqueta))
            .route("/api/respaldo", web::get().to(descargar_respaldo))
            .route(
                "/api/respaldo/restaurar",
                web::post().to(restaurar_respaldo),
            );

        if directorio_web.is_dir() {
            app.service(Files::new("/", directorio_web.clone()).index_file("index.html"))
        } else {
            app
        }
    })
    .bind(("127.0.0.1", 8080))?
    .run();

    #[cfg(not(debug_assertions))]
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(1));
        if let Err(error) = abrir_navegador("http://127.0.0.1:8080") {
            eprintln!("No se pudo abrir el navegador automáticamente: {error}");
            eprintln!("Abre http://127.0.0.1:8080 manualmente.");
        }
    });

    let resultado = server.await;
    drop(bloqueo_instancia);
    resultado
}

#[cfg(not(debug_assertions))]
fn abrir_navegador(url: &str) -> io::Result<()> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn()?;
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        adquirir_bloqueo_instancia, cargar_etiquetas, cargar_productos, guardar_productos,
        normalizar_codigo, Producto, RutasDatos,
    };
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn directorio_temporal(nombre: &str) -> PathBuf {
        let instante = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "consulta-precios-{nombre}-{}-{instante}",
            std::process::id()
        ))
    }

    fn producto_con_codigo(codigo: Option<&str>) -> Producto {
        Producto {
            id: String::new(),
            codigo: codigo.map(str::to_owned),
            nombre: "Cecina".to_owned(),
            descripcion: "A granel".to_owned(),
            precio: 5000.0,
            etiquetas: vec!["carnicería".to_owned()],
        }
    }

    #[test]
    fn normaliza_codigo_vacio_como_producto_sin_codigo() {
        let mut producto = producto_con_codigo(Some("  "));
        normalizar_codigo(&mut producto);
        assert_eq!(producto.codigo, None);
    }

    #[test]
    fn conserva_codigo_de_barras_sin_espacios() {
        let mut producto = producto_con_codigo(Some(" 7800120171115 "));
        normalizar_codigo(&mut producto);
        assert_eq!(producto.codigo.as_deref(), Some("7800120171115"));
    }

    #[test]
    fn no_trata_un_catalogo_ausente_como_vacio() {
        let directorio = directorio_temporal("ausente");
        fs::create_dir_all(&directorio).unwrap();

        let error = cargar_productos(&RutasDatos::nueva(directorio.clone())).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!directorio.join("data.json").exists());
        fs::remove_dir_all(directorio).unwrap();
    }

    #[test]
    fn rechaza_un_catalogo_json_corrupto() {
        let directorio = directorio_temporal("corrupto");
        fs::create_dir_all(&directorio).unwrap();
        fs::write(directorio.join("data.json"), "{contenido inválido").unwrap();

        let error = cargar_productos(&RutasDatos::nueva(directorio.clone())).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        fs::remove_dir_all(directorio).unwrap();
    }

    #[test]
    fn rechaza_un_archivo_de_etiquetas_json_corrupto() {
        let directorio = directorio_temporal("etiquetas-corruptas");
        fs::create_dir_all(&directorio).unwrap();
        fs::write(directorio.join("etiquetas.json"), "{contenido inválido").unwrap();

        let error = cargar_etiquetas(&RutasDatos::nueva(directorio.clone()), &[]).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        fs::remove_dir_all(directorio).unwrap();
    }

    #[test]
    fn evita_una_segunda_instancia_y_libera_el_bloqueo_al_cerrar() {
        let directorio = directorio_temporal("bloqueo");
        fs::create_dir_all(&directorio).unwrap();
        let ruta_bloqueo = directorio.join("instancia.lock");
        let primera_instancia = adquirir_bloqueo_instancia(&ruta_bloqueo).unwrap().unwrap();

        assert!(adquirir_bloqueo_instancia(&ruta_bloqueo).unwrap().is_none());

        drop(primera_instancia);
        let segunda_instancia = adquirir_bloqueo_instancia(&ruta_bloqueo).unwrap().unwrap();
        drop(segunda_instancia);
        fs::remove_dir_all(directorio).unwrap();
    }

    #[test]
    fn guarda_catalogo_atomico_y_reemplaza_el_archivo_anterior() {
        let directorio = directorio_temporal("atomico");
        fs::create_dir_all(&directorio).unwrap();
        let rutas = RutasDatos::nueva(directorio.clone());

        guardar_productos(&rutas, &[producto_con_codigo(Some("123"))]).unwrap();
        let guardados = cargar_productos(&rutas).unwrap();
        assert_eq!(guardados.len(), 1);
        assert_eq!(guardados[0].id, "123");

        guardar_productos(&rutas, &[]).unwrap();
        assert!(cargar_productos(&rutas).unwrap().is_empty());
        let archivos = fs::read_dir(&directorio)
            .unwrap()
            .map(|entrada| entrada.unwrap().file_name())
            .collect::<Vec<_>>();
        assert_eq!(archivos, vec!["data.json"]);
        fs::remove_dir_all(directorio).unwrap();
    }

    #[test]
    fn carga_productos_anteriores_con_foto_y_sin_id_ni_etiquetas() {
        let producto: Producto = serde_json::from_str(
            r#"{"codigo":"7800120171115","nombre":"Vivo","descripcion":"Cereal","precio":1234.0,"foto":"https://example.com/foto.jpg"}"#,
        )
        .unwrap();

        assert_eq!(producto.id, "");
        assert_eq!(producto.codigo.as_deref(), Some("7800120171115"));
        assert!(producto.etiquetas.is_empty());
    }

    #[test]
    fn normaliza_y_deduplica_etiquetas() {
        let mut etiquetas = vec![
            " Carnicería ".to_owned(),
            "carnicería".to_owned(),
            "".to_owned(),
            "A granel".to_owned(),
        ];

        super::normalizar_lista_etiquetas(&mut etiquetas);

        assert_eq!(etiquetas, vec!["A granel", "Carnicería"]);
    }

    #[test]
    fn rechaza_respaldo_con_version_incompatible() {
        let respaldo = super::Respaldo {
            version: 2,
            productos: Vec::new(),
            etiquetas: Vec::new(),
        };

        assert!(super::validar_respaldo(respaldo).is_err());
    }

    #[test]
    fn limpia_y_valida_productos_del_respaldo() {
        let respaldo = super::Respaldo {
            version: 1,
            productos: vec![producto_con_codigo(Some(" 123 "))],
            etiquetas: vec![" Carnicería ".to_owned()],
        };

        let respaldo = super::validar_respaldo(respaldo).unwrap();
        assert_eq!(respaldo.productos[0].id, "123");
        assert_eq!(respaldo.productos[0].codigo.as_deref(), Some("123"));
        assert_eq!(respaldo.etiquetas, vec!["Carnicería"]);
    }
}
