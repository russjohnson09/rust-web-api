# Quality goals

Modelled on the [arc42 quality model](https://quality.arc42.org/):
every goal is a measurable requirement, not an aspiration. Tags are
arc42's dimension names.

| Quality | Tag | Requirement | Verified by |
|---|---|---|---|
| Testability | #maintainable | `cargo test` green on every change | `cargo test` + CI |
| Build correctness | #reliable | Dockerfile produces a static musl artifact that boots | `docker` job in `.github/workflows/ci.yml` |
| Performance | #efficient | warm request p95 < 100 ms; cold start < 60 s (Render free spin-up) | `cargo run --bin smoke` in `scripts/` |
| Availability | #reliable | `/health` returns 200 whenever the service is up | Render health check + smoke test |
| Observability | #reliable | deployed build identifiable via `/status` (build_time + git_sha) | `/status` response vs commit |
| Understandability | #maintainable | typed handlers; short functions; docs index current | code review |

## Writing new quality requirements

Use arc42's scenario form: **context + stimulus -> observable response +
acceptance criterion**. Vague ("the API should be fast") is rejected;
measurable ("warm p95 < 100 ms on the free instance") is accepted.
