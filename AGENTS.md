# AGENTS.md

## This is a Loco app

[Loco](https://loco.rs) = Rails for Rust. When unsure, do it "the way
Rails does it." A full framework skill ships at
**`.agents/skills/loco/`** - read `SKILL.md` first, `doctrine.md`
before writing code, `api-index.md`/`sea-orm-index.md` before guessing
API names, `recipes/` per task.

The three rules:

1. **Generate, then edit.** `cargo loco generate <thing>` writes the
   file AND the wiring; hand-wiring is where 404s come from.
2. **Use the batteries.** ORM, queue, scheduler, tasks, cache,
   test harness are built in - do not add crates for what Loco does.
3. **Fat model, slim controller.** Domain logic on the model;
   handlers parse, call a model method, render.

## Doc conventions

- Keep doc files **short and single-topic**; group under `docs/`.
- `README.md` is the index - update it when adding/moving docs.
- Cite sources + record a "checked" date on volatile claims
  (limits, preview status, versions).
- ASCII only - no unicode punctuation.

## Build / runtime

- **Docker only.** The repo `Dockerfile` (musl static ->
  distroless/static, binary + `config/`) is the deploy artifact;
  do not use Render's native Rust runtime. CI builds the same
  Dockerfile, so CI == prod.
- `cargo build --locked` everywhere; `Cargo.lock` is committed.
- Deps: small, well-aged crates. `BUILD_TIME` is baked via `env!()`
  in the Dockerfile - surfaced at `/status` for deploy identity.

## Repo layout

- `src/` - the deployed Loco app (controllers/models/views + app.rs
  hooks + bin/main.rs CLI). `src/models/_entities/` is generated -
  never hand-edit.
- `migration/` - sea-orm migrations; `auto_migrate` runs them on boot.
- `config/` - per-env yaml; secrets come via `get_env` interpolation
  only - application code never reads `std::env::var`.
- `scripts/` - **non-deployed** cargo project; one bin per script.
- `local/` - gitignored scratch (Neon URL etc.). Never commit it.
- `docs/` - project docs; `docs/quality/goals.md` = arc42 requirements.

## Secrets

- Env vars only (`DATABASE_URL`, `RENDER_GIT_COMMIT`, `LOG_LEVEL`,
  `PORT` injected). Render vars are write-only.
- DB tokens are DB-scoped. Never commit or log connection strings.

## Environments

- dev: sqlite `local.db` by default; `DATABASE_URL` -> Neon for real.
- test: sqlite file, `dangerously_recreate` for isolation.
- prod (`LOCO_ENV=production`): postgres via `DATABASE_URL`, no
  defaults - missing env fails at boot.

## Before calling it done

- `cargo fmt --all` && `cargo clippy --all-targets -- -D warnings`
- `cargo test` green
- No entity serialized straight to a response; no `tokio::spawn`;
  no `std::env::var`; no `.unwrap()` in a handler.
