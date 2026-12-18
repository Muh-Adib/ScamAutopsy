# ScamAutopsy

ScamAutopsy reviews suspicious messages using a Nebius Token Factory model and DNS lookups. People enter their own API token and model ID in the browser. The token is sent over HTTPS with the analysis request and is not stored by the app.

## Run locally

```sh
npm install
npm run build
npm start
```

Open `http://localhost:3000`. Enter a Token Factory API token and model ID in the app before analyzing a message.

## Deploy

This repository includes a Render Blueprint. Connect the GitHub repository in Render and deploy `render.yaml`. The service serves the built app and API from one Node process. The resulting `https://*.onrender.com` URL can be used as the public demo URL. Free services may sleep when idle.

## Fetch.ai agent

The optional agent request field expects a public HTTPS endpoint that accepts `POST` JSON shaped as `{ "text": "..." }`. The app reports the response and measured round-trip time. Register and publish a compatible agent on Agentverse before entering its endpoint.
