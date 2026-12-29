# Datastore: Turso (libsql)

Checked 2026-12-29.

## What it is

- Turso = managed SQLite-compatible databases (libSQL engine).
  One product, one shape: "a database" is the unit - no KV/document
  store offered. Free tier: 100 DBs, 5 GB storage, 500M row
  reads/mo. Now part of Supabase (terms as of Dec 2026).
- This service uses the `libsql` crate (v0.10). Connection modes:
  - `Builder::new_remote(url, token)` - HTTPS to Turso
  - `Builder::new_local(path)` - plain local sqlite file
  - (unused) `new_remote_replica` - local file synced to remote;
    worth revisiting if read latency matters

## Connection selection (src/main.rs `connect()`)

- `TURSO_DATABASE_URL` + `TURSO_AUTH_TOKEN` both set -> remote Turso
- otherwise -> `local.db` in the working dir (gitignored). This is
  the intended local-dev path; nothing to configure.

## Schema

- `scores(id INTEGER PK, player TEXT, score INTEGER)` created with
  `CREATE TABLE IF NOT EXISTS` at startup in `connect()`. No
  migration tool yet - revisit if schema grows beyond a table or two.

## Token hygiene

- Create a DB-scoped token: `turso db tokens create rust-web-api-prod`
- Token lives only in Render env vars (write-only after save) and
  optionally a local gitignored file. Never log env vars, never
  commit them.

## Why Turso is hard to use (with ORMs)

Checked 2026-12-29. Source: SeaQL/sea-orm issue #2763, Turso docs.

- **Remote Turso speaks hrana** (`libsql://` over HTTP/WebSocket) -
  a protocol only the `libsql` crate implements. sqlx does NOT speak
  it, and every Rust ORM (SeaORM, Diesel) sits on sqlx or its own
  sync driver. No official SeaORM libsql backend exists; maintainers
  suggest generating SQL via sea-query and executing through libsql
  bindings by hand.
- **Community adapters are immature** (as of Dec 2026):
  `sea-orm-turso-driver` is embedded Limbo only (no remote), and
  `gproxy-seaorm`'s `LibsqlConnection` lacks `TransactionTrait`
  (no interactive transactions). Both are ~0.1.x - fails the
  well-aged-deps rule.
- **Local `.db` files are plain SQLite** - SeaORM's
  `sqlite://` driver opens them fine. So ORMs work for local dev
  but NOT for the remote managed DB: split-brain drivers.
- **If an ORM becomes a requirement** (e.g. moving to Loco/SeaORM):
  the clean path is Neon Postgres (free tier, sqlx-native), not a
  Turso adapter. Do not adopt a 0.1.x adapter for prod data.
