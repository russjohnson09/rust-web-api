---
title: rust-web-api
tagline: A small, fast HTTP API for player scores - built on Loco, the Rails-style framework for Rust.
---

## Features

- **Score tracking** - submit and list high scores through `POST`/`GET /api/scores`
- **User accounts** - register, log in, and call the API with JWT auth
- **Interactive docs** - explore every endpoint in the built-in OpenAPI UI

## Quick start

```sh
curl -X POST https://your-host/api/auth/register \
  -H 'content-type: application/json' \
  -d '{"name":"Ada","email":"ada@example.com","password":"secret"}'
```

## Links

- [API documentation](/api-docs)
- [Deploy status](/status)

---

*Edit this page in `content/pages/index.md`. Any other `.md` file in
`content/pages/` is served at `/<name>` - for example `about.md` at `/about`.*
