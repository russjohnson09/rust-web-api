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
- **Auto-deploy requires the GitHub App connection.** A service
  created by pasting a "public git repository" URL clones fine but
  gets NO push webhook - builds never trigger even though the
  Auto-Deploy toggle says "on commit". Symptom: pushes land, no
  deploy starts; fix by recreating the service via Git Provider ->
  GitHub. Verify the repo has a webhook/`gh api repos/.../hooks`.
- Saving env vars triggers a redeploy of the SAME commit.
- `/status` returns `build_time` (baked at image build) +
  `git_sha` (`RENDER_GIT_COMMIT`) - use it to confirm which build
  is live: `cargo run --bin smoke` in `scripts/` prints it.
- DNS: CNAME `api` -> `rust-web-api.onrender.com` at Namecheap
  (registrar-servers.com). Render manages the TLS cert after domain
  verification. Verification can fail on stale NXDOMAIN caches -
  just retry after ~30-60 min.

## Environment variables (Render -> Environment)

| Var | Purpose |
|---|---|
| `PORT` | Injected by Render (default 10000) - do not set |
| `DATABASE_URL` | Neon postgres URI (required; no default -> boot fails if unset) |
| `RENDER_GIT_COMMIT` | Injected by Render -> surfaced at `/status` |
| `LOCO_ENV` | Set to `production` in the Dockerfile |
| `LOG_LEVEL` | optional, defaults `info` in prod |

## Free-tier limits to remember

- Web service spins down after **15 min idle**; ~1 min cold start
  on wake (Rust binary helps - app-level start is ~ms, most of the
  time is Render's spin-up).
- Ephemeral filesystem - `local.db` written on Render does NOT
  survive spin-down. Real data must go to Neon.
- Free Postgres expires after 30 days; free Key Value loses data on
  restart. Neither is usable for persistence - hence external Neon.
- 750 instance-hours/month across the workspace; spun-down time is
  free.
