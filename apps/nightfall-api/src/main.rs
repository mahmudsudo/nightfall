use axum::{
    Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use nightfall_engine::{DemoConfig, run_demo, verify_receipt_integrity};
use serde_json::{Value, json};
use std::net::SocketAddr;

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "nightfall-api",
        "execution_mode": "simulation"
    }))
}

async fn demo() -> Result<Json<Value>, (StatusCode, String)> {
    let receipt = run_demo(DemoConfig::default())
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    let integrity_valid = verify_receipt_integrity(&receipt)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    let mut value = serde_json::to_value(receipt)
        .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;

    value["integrity_valid"] = json!(integrity_valid);
    value["execution_performed"] = json!(false);
    Ok(Json(value))
}

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_owned());
    let bind = std::env::var("NIGHTFALL_BIND")
        .unwrap_or_else(|_| format!("0.0.0.0:{port}"));
    let address: SocketAddr = bind.parse().expect("valid bind address");

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/demo/pcp", post(demo));

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind TCP listener");
    println!("NIGHTFALL API listening on {address} (simulation mode)");
    axum::serve(listener, app).await.expect("serve HTTP requests");
}
