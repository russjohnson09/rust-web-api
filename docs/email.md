# Email

Transactional email (welcome, password reset, magic link) is sent via
**Resend** over SMTP using Loco's built-in mailer.

## Why Resend

- Free tier: 3,000 emails/month, 100/day - far beyond reset/welcome volume
  for this API. (Checked 2026-12-29; limits change - verify at the source:
  <https://resend.com/docs/knowledge-base/account-quotas-and-limits>)
- SMTP relay works with Loco's lettre-based mailer - no API client needed.
- Domain verification is DKIM/SPF records on a domain we already own.
- Alternatives considered: Mailjet (6,000/mo, logo on free emails),
  Brevo (~300/day, approval gate), SMTP2GO (1,000/mo), Gmail app password
  (sends as a gmail address - dev only).

## Setup

1. Resend dashboard: create an API key.
2. Domains -> add `russjohnson09.com` (or a subdomain like
   `mail.russjohnson09.com`), copy the DKIM/SPF records into Namecheap
   DNS, verify. Sending from an unverified domain fails.
3. Render env vars:

   | Var | Value |
   |---|---|
   | `MAILER_HOST` | `smtp.resend.com` (default in config, optional) |
   | `MAILER_PORT` | `465` (default in config, optional) |
   | `MAILER_USER` | `resend` (literal string, optional) |
   | `MAILER_PASSWORD` | the Resend API key (**required**) |
   | `JWT_SECRET` | random secret (**required**, e.g. `openssl rand -hex 32`) |
   | `HOST` | `https://api.russjohnson09.com` (**required for links**) |

   `HOST` builds the links inside emails (reset link is
   `{HOST}/reset#{token}`) - without it mails point at `localhost`.
   `MAILER_*` values other than the password have Resend-correct
   defaults in `config/production.yaml`.

4. Optional startup check: set `NOTIFY_RUST_APP_STARTUP_EMAIL` to an
   address and the app sends it a "rust-web-api startup" mail on every
   boot - a one-line proof SMTP is wired correctly (logged, non-fatal).
   Works locally too: set it while running the dev mailer and the mail
   lands in mailpit.

## Local dev

`config/development.yaml` points at localhost:1025 - run a catcher
(`docker run -p 1025:1025 -p 8025:8025 axllent/mailpit`, inbox at
<http://localhost:8025>) or set `stub: true` under `mailer:` to record
deliveries in memory. Tests always use the stub (`config/test.yaml`).

## Notes

- The sender address in the mailer templates is Loco's default; set it to
  an address on the verified domain (e.g. `no-reply@russjohnson09.com`)
  once the domain is verified.
- Resend SMTP: username is the literal string `resend`, the password is
  the API key. Port 465 = implicit TLS (`secure: true`).
