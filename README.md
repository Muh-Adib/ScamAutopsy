# ScamAutopsy

ScamAutopsy reviews suspicious messages using a Nebius Token Factory model and DNS lookups. The API is written in Rust. People enter their own API token and model ID in the browser. The token is sent over HTTPS with the analysis request and is not stored by the app.

## Run locally

```sh
npm install
npm run build
cargo run --bin scamautopsy-api
```

Open `http://localhost:3000`. Enter a Token Factory API token and model ID in the app before analyzing a message.

## Deploy

This repository includes a Vercel configuration and Rust serverless functions. Import it from GitHub as a personal Hobby project. Vercel serves the Vite build and compiles the Rust API handlers. The resulting HTTPS Vercel URL can be used as the public demo URL.

## Fetch.ai agent

The optional agent request field expects a public HTTPS endpoint that accepts `POST` JSON shaped as `{ "text": "..." }`. The app reports the response and measured round-trip time. Register and publish a compatible agent on Agentverse before entering its endpoint.
