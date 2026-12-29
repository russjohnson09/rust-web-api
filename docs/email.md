# Email

Transactional email (welcome, password reset, magic link) is sent via
**Resend**.

## Transport: REST, not SMTP

Render free web services block outbound SMTP - ports 25/465/587 are
hard-blocked, and TLS to resend.com on alternate ports is cut mid-
handshake ([Render docs](https://render.com/docs/outbound-connections),
[changelog](https://render.com/changelog/free-web-services-will-no-longer-allow-outbound-traffic-to-smtp-ports)).
So production sends through Resend's REST API over HTTPS 443 instead:
`mailers::send` in `src/mailers/mod.rs` dispatches to `resend::send`
when `RESEND_API_KEY` (or `MAILER_PASSWORD`) is set, and falls back to
Loco's SMTP mailer otherwise (mailpit in dev, in-memory stub in tests).

## Why Resend

- Free tier: 3,000 emails/month, 100/day - far beyond reset/welcome
  volume for this API. (Checked 2026-12-29; limits change - verify at
  <https://resend.com/docs/knowledge-base/account-quotas-and-limits>)
- REST API + SMTP both available; REST dodges Render's SMTP block.
- Free tier also includes inbound: 3 shared inboxes and email receiving
  at a `<id>.resend.app` domain (or your domain + MX record). Received
  mail counts against the same quota.
- Alternatives considered: Mailjet (6,000/mo, logo on free emails),
  Brevo (~300/day, approval gate), SMTP2GO (1,000/mo), Gmail app
  password (dev only).

## Setup

1. Resend dashboard: create an API key.
2. Domains -> add `russjohnson09.com` (or a subdomain), copy DKIM/SPF
   records into Namecheap DNS, verify. Until verified, sends must use
   `from: onboarding@resend.dev` and only reach the account owner's
   email - that is the code default (`MAILER_FROM` overrides later).
3. Render env vars:

   | Var | Value |
   |---|---|
   | `RESEND_API_KEY` | the Resend API key (**required**; `MAILER_PASSWORD` also accepted) |
   | `JWT_SECRET` | random secret (**required**, e.g. `openssl rand -hex 32`) |
   | `HOST` | `https://russjohnson09.com` (**required for links**) |
   | `MAILER_FROM` | sender once domain verified, e.g. `no-reply@russjohnson09.com` (optional) |

   `HOST` builds the links inside emails (reset link is
   `{HOST}/reset#{token}`). It must point at the **frontend**
   (russjohnson09.com), not the API - the app owns the /reset and
   /verify routes that consume the tokens.
   The `mailer.smtp` block in `config/production.yaml` remains only as
   the non-Resend fallback; it is unusable on Render free.

4. Optional startup check: set `NOTIFY_RUST_APP_STARTUP_EMAIL` to an
   address and the app sends it a "rust-web-api startup" mail on every
   boot - a one-line proof the mail path works (logged, non-fatal).

## Local dev

`config/development.yaml` points at localhost:1025 - run a catcher
(`docker run -p 1025:1025 -p 8025:8025 axllent/mailpit`, inbox at
<http://localhost:8025>) or set `stub: true` under `mailer:`. To test
the real Resend path locally, set `RESEND_API_KEY` in your shell - the
dispatcher prefers it whenever present. Tests always use the stub.
