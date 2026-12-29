# rust-web-api

Small Rust HTTP API (axum + libsql/Turso), deployed as a Docker
container on Render's free tier.

## Endpoints

| Route | Method | Description |
|---|---|---|
| `/` | GET | Banner |
| `/health` | GET | `{"status":"ok"}` for platform health checks |
| `/status` | GET | `build_time` + `git_sha` of the running build |
| `/api/scores` | GET | Top 10 scores, JSON array |
| `/api/scores` | POST | Submit `{"player": "...", "score": 123}` -> 201 |

## Run locally

    cargo run          # uses local.db (no config needed)
    cargo test         # in-process route tests, no server needed

Set `TURSO_DATABASE_URL` + `TURSO_AUTH_TOKEN` to use a remote Turso
database instead of `local.db`.

## Scripts

`scripts/` is a separate cargo project (non-deployed). One binary
per script - `cargo run --bin smoke` from `scripts/` runs the smoke
test against the live API (or `API_URL` / first arg to override).

## Docs

| File | Contents |
|---|---|
| `docs/datastore.md` | Turso/libsql setup, schema, env vars |
| `docs/deployment.md` | Render deploy, custom domain, free-tier limits |
| `docs/quality/goals.md` | arc42 quality requirements + how to write them |
