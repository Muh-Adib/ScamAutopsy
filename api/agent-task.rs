use http_body_util::BodyExt;
use scamautopsy_api::{AgentInput, error, run_agent_task};
use serde_json::Value;
use vercel_runtime::{Error, Request, run, service_fn};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> Result<Value, Error> {
    let body = req.into_body().collect().await?.to_bytes();
    let input: AgentInput = match serde_json::from_slice(&body) {
        Ok(input) => input,
        Err(_) => return Ok(error("Request must include message text and agent URL.")),
    };
    Ok(run_agent_task(input.text, input.agent_url).await)
}
