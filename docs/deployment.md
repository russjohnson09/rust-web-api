# Deployment: Render free tier

Checked 2026-12-29.
Live at https://api.russjohnson09.com (also
https://rust-web-api.onrender.com).

## Service config

- Runtime: **Docker** (uses the repo `Dockerfile` - musl static
  binary on `gcr.io/distroless/static`, ~10-20 MB image). CI parity:
  the `docker` job in `.github/workflows/ci.yml` builds the same
  Dockerfile on every push.
- Auto-deploy on push to `main` (Settings -> Build & Deploy).
  Each build consumes free pipeline minutes - batch pushes.
- DNS: CNAME `api` -> `rust-web-api.onrender.com` at Namecheap
  (registrar-servers.com). Render manages the TLS cert after domain
  verification. Verification can fail on stale NXDOMAIN caches -
  just retry after ~30-60 min.

## Environment variables (Render -> Environment)

| Var | Purpose |
|---|---|
| `PORT` | Injected by Render (default 10000) - do not set |
| `TURSO_DATABASE_URL` | `libsql://<db>-<org>.turso.io` |
| `TURSO_AUTH_TOKEN` | DB-scoped token (`turso db tokens create`) |
| `RUST_LOG` | `info` - enables the request/startup logs |

## Free-tier limits to remember

- Web service spins down after **15 min idle**; ~1 min cold start
  on wake (Rust binary helps - app-level start is ~ms, most of the
  time is Render's spin-up).
- Ephemeral filesystem - `local.db` written on Render does NOT
  survive spin-down. Real data must go to Turso.
- Free Postgres expires after 30 days; free Key Value loses data on
  restart. Neither is usable for persistence - hence external Turso.
- 750 instance-hours/month across the workspace; spun-down time is
  free.
