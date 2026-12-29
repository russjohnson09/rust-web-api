# rust-web-api

Small HTTP API built on [Loco](https://loco.rs) (Rails for Rust:
axum + SeaORM) deployed as a Docker container on Render's free tier,
backed by Neon Postgres.

## Endpoints

| Route | Method | Description |
|---|---|---|
| `/` | GET | Splash page (HTML, from `content/pages/index.md`) |
| `/{page}` | GET | Any other markdown page in `content/pages/` |
| `/health` | GET | `{"status":"ok"}` for platform health checks |
| `/status` | GET | `build_time` + `git_sha` of the running build |
| `/_health`, `/_ping` | GET | Loco built-ins |
| `/api/scores` | GET | Top 10 scores, JSON array |
| `/api/scores` | POST | Submit `{"player": "...", "score": 123}` -> 201 |
| `/api/auth/register` | POST | `{"name","email","password"}` -> user |
| `/api/auth/login` | POST | `{"email","password"}` -> JWT |
| `/api/auth/current` | GET | Current user (`Authorization: Bearer <jwt>`) |
| `/api/auth/verify/{token}` | GET | Confirm email from verification link |
| `/api/auth/forgot` | POST | `{"email"}` -> password-reset email |
| `/api/auth/reset` | POST | `{"token","password"}` -> new password set |
| `/api/auth/magic-link` | POST | `{"email"}` -> login link email |
| `/api/auth/magic-link/{token}` | GET | Consume magic link -> JWT |
| `/api/auth/resend-verification-mail` | POST | Resend the verify email |

## Run locally

    cargo loco start   # sqlite local.db by default (no config needed)
    cargo test         # sqlite test DB, zero setup

`DATABASE_URL` (see `local/neon`, gitignored) switches dev to the
Neon Postgres backend. `cargo loco` is an alias for `cargo run --`
(`.cargo/config.toml`).

## Pages

HTML pages are markdown files in `content/pages/`, embedded into the
binary at compile time (`include_dir!`) and rendered by
`src/views/pages.rs` through the shell at `src/views/pages/shell.html`.
`index.md` serves `/`; `foo.md` serves `/foo`. Optional Jekyll-style
front matter sets the hero: `title:` and `tagline:`. Edit a file and
rebuild - no other steps.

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

## API docs

OpenAPI 3.1 spec at `/api-docs/openapi.json` and Swagger UI at `/api-docs`
- point frontend codegen (openapi-generator, orval, openapi-typescript)
at the JSON URL.
