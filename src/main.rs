use axum::{routing::{get, post, delete,put}, Router, Json, extract::State};
use serde::{Serialize, Deserialize};
use sqlx::PgPool;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
struct Producto {
    id: i32,
    nombre: String,
    precio: f64,
}

#[derive(Deserialize)]
struct NuevoProducto {
    nombre: String,
    precio: f64,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let database_url = "postgres://postgres:1234@localhost:5432/postgres";
    let pool = PgPool::connect(database_url).await.unwrap();

    let app = Router::new()
        .route("/productos", get(get_productos))
        .route("/productos", post(agregar_producto))
        .route("/productos/{id}", delete(borrar_producto))  
        .route("/productos/{id}", put(actualizar_producto))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Servidor corriendo en http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn get_productos(State(pool): State<PgPool>) -> Json<Vec<Producto>> {
    let productos = sqlx::query_as!(Producto, "SELECT id, nombre, precio FROM productos")
        .fetch_all(&pool)
        .await
        .unwrap();
    Json(productos)
}

async fn agregar_producto(
    State(pool): State<PgPool>,
    Json(nuevo): Json<NuevoProducto>,
) -> Json<Producto> {
    let producto = sqlx::query_as!(
        Producto,
        "INSERT INTO productos (nombre, precio) VALUES ($1, $2) RETURNING id, nombre, precio",
        nuevo.nombre,
        nuevo.precio
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    Json(producto)
}

async fn borrar_producto(
    State(pool): State<PgPool>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> &'static str {
    sqlx::query!("DELETE FROM productos WHERE id = $1", id)
        .execute(&pool)
        .await
        .unwrap();
    "Producto borrado"
}
    async fn actualizar_producto(
    State(pool): State<PgPool>,
    axum::extract::Path(id): axum::extract::Path<i32>,
    Json(datos): Json<NuevoProducto>,
) -> Json<Producto> {
    let producto = sqlx::query_as!(
        Producto,
        "UPDATE productos SET nombre = $1, precio = $2 WHERE id = $3 RETURNING id, nombre, precio",
        datos.nombre,
        datos.precio,
        id
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    
    Json(producto)
}

