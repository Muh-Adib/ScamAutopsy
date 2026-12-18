use http_body_util::BodyExt;
use scamautopsy_api::{AnalyzeInput, analyze, error};
use serde_json::{Value, json};
use vercel_runtime::{Error, Request, run, service_fn};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> Result<Value, Error> {
    let (parts, body) = req.into_parts();
    let token = parts.headers.get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer ").or_else(|| v.strip_prefix("bearer ")))
        .unwrap_or("").to_owned();
    let body = body.collect().await?.to_bytes();
    let input: AnalyzeInput = match serde_json::from_slice(&body) {
        Ok(input) => input,
        Err(_) => return Ok(error("Request must include message text and model ID.")),
    };
    let result = analyze(input.text, input.model, token).await;
    if result.get("error").is_some() { Ok(json!({"error":result["error"]})) } else { Ok(result) }
}
