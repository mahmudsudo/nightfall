use axum::{http::StatusCode,routing::{get,post},Json,Router};
use nightfall_engine::{run_demo,verify_receipt_integrity,DemoConfig};
use serde_json::{json,Value};
use std::net::SocketAddr;
async fn health()->Json<Value>{Json(json!({"status":"ok","service":"nightfall-api","execution_mode":"simulation"}))}
async fn demo()->Result<Json<Value>,(StatusCode,String)>{
 let r=run_demo(DemoConfig::default()).map_err(|e|(StatusCode::INTERNAL_SERVER_ERROR,e.to_string()))?;
 let valid=verify_receipt_integrity(&r).map_err(|e|(StatusCode::INTERNAL_SERVER_ERROR,e.to_string()))?;
 let mut v=serde_json::to_value(r).map_err(|e|(StatusCode::INTERNAL_SERVER_ERROR,e.to_string()))?;
 v["integrity_valid"]=json!(valid);v["execution_performed"]=json!(false);Ok(Json(v))
}
#[tokio::main]async fn main(){
 let app=Router::new().route("/health",get(health)).route("/v1/demo/pcp",post(demo));
 let addr:SocketAddr=std::env::var("NIGHTFALL_BIND").unwrap_or_else(|_|"0.0.0.0:8080".into()).parse().expect("valid bind address");
 let listener=tokio::net::TcpListener::bind(addr).await.expect("bind");
 println!("NIGHTFALL API listening on {addr} (simulation mode)");
 axum::serve(listener,app).await.expect("serve");
}
