use axum::{Json, Router, extract::State, http::HeaderMap, routing::{get, post}};
use scamautopsy_api::{AnalyzeInput, AgentInput, analyze, error, run_agent_task};
use serde_json::{Value, json};
use std::{env, net::SocketAddr};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/api/health", get(|| async { Json(json!({"ok": true})) }))
        .route("/api/analyze", post(analyze_handler))
        .route("/api/agent-task", post(agent_handler))
        .fallback_service(ServeDir::new("public").append_index_html_on_directories(true))
        .with_state(());
    let port = env::var("PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(address).await.expect("bind HTTP listener");
    axum::serve(listener, app).await.expect("serve ScamAutopsy");
}

async fn analyze_handler(headers: HeaderMap, Json(input): Json<AnalyzeInput>) -> Json<Value> {
    let token = headers.get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer ").or_else(|| v.strip_prefix("bearer ")))
        .unwrap_or("").to_owned();
    let result = analyze(input.text, input.model, token).await;
    Json(result)
}

async fn agent_handler(Json(input): Json<AgentInput>) -> Json<Value> {
    if input.agent_url.is_empty() { return Json(error("Enter a valid HTTPS agent request URL.")); }
    Json(run_agent_task(input.text, input.agent_url).await)
}
