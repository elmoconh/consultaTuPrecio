use actix_web::{web, App, HttpServer, HttpResponse};
use actix_cors::Cors;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Producto {
    codigo: String,
    nombre: String,
    descripcion: String,
    precio: f64,
    foto: String,
}

struct AppState {
    productos: Mutex<Vec<Producto>>,
}

// Rutas
async fn get_productos(data: web::Data<AppState>) -> HttpResponse {
    let productos = data.productos.lock().unwrap();
    HttpResponse::Ok().json(productos.clone())
}

async fn agregar_producto(
    producto: web::Json<Producto>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let mut productos = data.productos.lock().unwrap();
    
    // Verificar si ya existe
    if productos.iter().any(|p| p.codigo == producto.codigo) {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "El código ya existe"
        }));
    }

    productos.push(producto.into_inner());
    guardar_productos(&productos);
    HttpResponse::Created().json(productos.clone())
}

async fn actualizar_producto(
    codigo: web::Path<String>,
    producto: web::Json<Producto>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let codigo_str = codigo.into_inner();
    let mut productos = data.productos.lock().unwrap();
    
    if let Some(index) = productos.iter().position(|p| p.codigo == codigo_str) {
        productos[index] = producto.into_inner();
        guardar_productos(&productos);
        HttpResponse::Ok().json(productos.clone())
    } else {
        HttpResponse::NotFound().json(serde_json::json!({
            "error": "Producto no encontrado"
        }))
    }
}

async fn eliminar_producto(
    codigo: web::Path<String>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let codigo_str = codigo.into_inner();
    let mut productos = data.productos.lock().unwrap();
    
    if let Some(index) = productos.iter().position(|p| p.codigo == codigo_str) {
        productos.remove(index);
        guardar_productos(&productos);
        HttpResponse::Ok().json(productos.clone())
    } else {
        HttpResponse::NotFound().json(serde_json::json!({
            "error": "Producto no encontrado"
        }))
    }
}

// Funciones de utilidad
fn cargar_productos() -> Vec<Producto> {
    let path = "../data.json";
    
    if Path::new(path).exists() {
        if let Ok(contenido) = fs::read_to_string(path) {
            if let Ok(productos) = serde_json::from_str(&contenido) {
                return productos;
            }
        }
    }
    
    Vec::new()
}

fn guardar_productos(productos: &[Producto]) {
    let path = "../data.json";
    if let Ok(json) = serde_json::to_string_pretty(productos) {
        let _ = fs::write(path, json);
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let productos = cargar_productos();
    let app_state = web::Data::new(AppState {
        productos: Mutex::new(productos),
    });

    println!("🚀 Servidor corriendo en http://localhost:8080");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();

        App::new()
            .app_data(app_state.clone())
            .wrap(cors)
            .route("/api/productos", web::get().to(get_productos))
            .route("/api/productos", web::post().to(agregar_producto))
            .route("/api/productos/{codigo}", web::put().to(actualizar_producto))
            .route("/api/productos/{codigo}", web::delete().to(eliminar_producto))
    })
    //.bind("127.0.0.1:8080")?
       .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
