use axum::{
    Json, Router,
    http::StatusCode,
    response::Html,
    routing::{get, post},
};
use nightfall_engine::{DemoConfig, run_demo, verify_receipt_integrity};
use serde_json::{Value, json};
use std::net::SocketAddr;

async fn index() -> Html<&'static str> {
    Html(
        r###"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="theme-color" content="#101827">
  <title>NIGHTFALL | Financial Control Plane</title>
  <style>
    :root { color-scheme: dark; font-family: Inter, ui-sans-serif, system-ui, sans-serif; background: #0b1120; color: #e5edf8; }
    * { box-sizing: border-box; }
    body { margin: 0; min-height: 100vh; display: grid; place-items: center; padding: 32px 18px; }
    main { width: min(720px, 100%); }
    .eyebrow { color: #8ea5c7; font-size: 12px; font-weight: 700; letter-spacing: .18em; }
    h1 { font-size: clamp(42px, 9vw, 72px); letter-spacing: -.06em; margin: 16px 0 8px; }
    p { color: #aab9ce; line-height: 1.7; }
    .status { display: inline-flex; align-items: center; gap: 9px; border: 1px solid #254b43; background: #102923; color: #a7f3d0; border-radius: 999px; padding: 7px 12px; font-size: 13px; }
    .dot { width: 8px; height: 8px; border-radius: 50%; background: #34d399; }
    .panel { margin-top: 30px; border: 1px solid #263449; border-radius: 16px; background: #111b2b; padding: 22px; }
    .links { display: flex; flex-wrap: wrap; gap: 12px; margin-top: 20px; }
    a { color: #d7e8ff; text-decoration: none; border: 1px solid #344862; border-radius: 10px; padding: 11px 14px; }
    a:hover { background: #1b2b40; }
    code { color: #b8d8ff; overflow-wrap: anywhere; }
    footer { margin-top: 28px; color: #71839c; font-size: 12px; }
  </style>
</head>
<body>
  <main>
    <div class="eyebrow">AUTONOMOUS FINANCIAL OPERATIONS</div>
    <h1>NIGHTFALL</h1>
    <p>A financial control plane for intelligent, policy-governed payments and treasury operations.</p>
    <div class="status"><span class="dot"></span> API online · Simulation mode</div>
    <section class="panel">
      <strong>Proof-Carrying Payments</strong>
      <p>The first vertical slice demonstrates a payment intent flowing through quote, risk assessment, policy decision, execution simulation and receipt integrity verification. No real funds move.</p>
      <div class="links">
        <a href="/health">API health</a>
        <a href="https://github.com/mahmudsudo/nightfall">GitHub repository ↗</a>
      </div>
      <p>Run the PCP demo with:</p>
      <code>curl -X POST https://nightfall-api-z3ac.onrender.com/v1/demo/pcp</code>
    </section>
    <footer> NIGHTFALL · Open financial infrastructure · Early development </footer>
  </main>
</body>
</html>"###,
    )
}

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
        .route("/", get(index))
        .route("/health", get(health))
        .route("/v1/demo/pcp", post(demo));

    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind TCP listener");
    println!("NIGHTFALL API listening on {address} (simulation mode)");
    axum::serve(listener, app).await.expect("serve HTTP requests");
}
