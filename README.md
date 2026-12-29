# rust-web-api

Small HTTP API built on [Loco](https://loco.rs) (Rails for Rust:
axum + SeaORM) deployed as a Docker container on Render's free tier,
backed by Neon Postgres.

## Endpoints

| Route | Method | Description |
|---|---|---|
| `/` | GET | Banner |
| `/health` | GET | `{"status":"ok"}` for platform health checks |
| `/status` | GET | `build_time` + `git_sha` of the running build |
| `/_health`, `/_ping` | GET | Loco built-ins |
| `/api/scores` | GET | Top 10 scores, JSON array |
| `/api/scores` | POST | Submit `{"player": "...", "score": 123}` -> 201 |

## Run locally

    cargo loco start   # sqlite local.db by default (no config needed)
    cargo test         # sqlite test DB, zero setup

`DATABASE_URL` (see `local/neon`, gitignored) switches dev to the
Neon Postgres backend. `cargo loco` is an alias for `cargo run --`
(`.cargo/config.toml`).

## Scripts

`scripts/` is a separate cargo project (non-deployed). One binary
per script - `cargo run --bin smoke` from `scripts/` runs the smoke
test against the live API (or `API_URL` / first arg to override).

## Docs

| File | Contents |
|---|---|
| `AGENTS.md` | Repo rules + Loco doctrine pointer |
| `.agents/skills/loco/` | Framework skill docs (API index, recipes) |
| `docs/datastore.md` | Postgres/Neon + why Turso was dropped |
| `docs/deployment.md` | Render deploy, custom domain, free-tier limits |
| `docs/quality/goals.md` | arc42 quality requirements |
