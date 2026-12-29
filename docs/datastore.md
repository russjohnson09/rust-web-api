# Datastore: Neon Postgres (SeaORM)

Checked 2026-12-29.

## Current setup

- **Prod**: Neon serverless Postgres (free tier: 1 GB/project,
  scale-to-zero compute, 100 CU-hrs/mo). Connection string lives in
  Render env `DATABASE_URL`; local copy in `local/neon` (gitignored).
- **Dev**: sqlite `local.db` (zero-setup default in
  `config/development.yaml`); `DATABASE_URL` switches to Neon.
- **Test**: sqlite file, `dangerously_recreate` for isolation.
- **ORM**: SeaORM 2 via Loco. Entities `src/models/_entities/`
  (generated, never edit); domain logic `src/models/scores.rs`;
  migrations in `migration/` run on boot (`auto_migrate`).

## Why not Turso/libsql (previous choice)

The first iteration used Turso (`libsql` crate). Constraints that
killed it once an ORM was wanted:

- **Remote Turso speaks hrana** (`libsql://` over HTTP/WebSocket) -
  only the `libsql` crate implements it. sqlx does NOT, and every
  Rust ORM sits on sqlx or a sync driver. No official SeaORM libsql
  backend (SeaQL/sea-orm#2763, still open).
- Community adapters are ~0.1.x (Dec 2026): `sea-orm-turso-driver`
  is embedded-Limbo only; `gproxy-seaorm`'s `LibsqlConnection`
  lacks `TransactionTrait`. Fails the well-aged-deps rule.
- Local `.db` files ARE plain sqlite (SeaORM `sqlite://` works) -
  but that gives split-brain drivers between dev and prod.

Revisit if SeaORM ships a first-class libsql backend or Turso's
Postgres-compatible surface matures. The `local.db` fallback pattern
was kept (as the dev/test sqlite path).
