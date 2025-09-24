
use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Deserialize)]
struct AddRequest {
    a: i64,
    b: i64,
}

#[derive(Serialize)]
struct AddResponse {
    sum: i64,
}

async fn health() -> &'static str {
    "ok"
}

async fn add(Json(payload): Json<AddRequest>) -> Json<AddResponse> {
    Json(AddResponse { sum: payload.a + payload.b })
}
#[tokio::main]
async fn main() {

    let app = Router::new()
        .route("/health", get(health))
        .route("/add", post(add));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {}", addr);
    axum_server::bind(addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
