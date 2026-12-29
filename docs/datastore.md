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
