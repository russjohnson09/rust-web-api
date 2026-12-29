# AGENTS.md

## Doc conventions

- Keep doc files **short and single-topic**; group under `docs/`.
- `README.md` is the index - update it when adding/moving docs.
- Cite sources + record a "checked" date on volatile claims
  (limits, preview status, versions).
- ASCII only - no unicode punctuation.

## Build / runtime

- **Docker only.** The repo `Dockerfile` (musl static ->
  distroless/static) is the deploy artifact; do not use Render's
  native Rust runtime. CI builds the same Dockerfile, so CI == prod.
- `cargo build --locked` everywhere; `Cargo.lock` is committed.
- Deps: small, well-aged crates. `BUILD_TIME` is baked via `env!()`
  in the Dockerfile - surfaced at `/status` for deploy identity.

## Repo layout

- `src/` - the deployed axum service (single binary).
- `scripts/` - **non-deployed** cargo project; one bin per script
  (`cargo run --bin <name>` from `scripts/`). Never referenced by
  the Dockerfile or root Cargo.toml.
- `docs/` - project docs; `docs/quality/goals.md` holds the arc42
  quality requirements.

## Secrets

- Env vars only (`TURSO_*`, `RUST_LOG`). Render vars are write-only.
- DB tokens are DB-scoped (`turso db tokens create <db>`), never
  org-wide. Never commit or log env vars / `.env` files.

## Datastore constraint

- Turso remote is reachable **only via the `libsql` crate** - no
  sqlx/ORM path. See `docs/datastore.md` before adding deps that
  assume sqlx-compatible databases.
