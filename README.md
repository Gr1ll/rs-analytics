# rs-analytics

A small Rust analytics service. It accepts telemetry events over HTTP, stores them in
PostgreSQL, aggregates them, and exposes the processed result as a JSON API. Processed data meant to be shown in an adminUI or similar.

- **Ingest** (`POST /events`) — protected by a per-source API key.
- **Query** (`GET /api/...`) — protected by user login (JWT), for the admin UI.

## Requirements

- Rust
- PostgreSQL
- `openssl` on `PATH` (used by `scripts/generate_api_key.sh` and `scripts/create_user.sh`)
- `psql` on `PATH` — or, if absent, a running Docker container with your Postgres
  instance (both scripts fall back to `docker exec`-ing into a container named
  `rs-analytics-pg`, override via `PG_CONTAINER=<name>`)

## Setup

```bash
cp .env.example .env
# edit .env: DATABASE_URL, BIND_ADDR, JWT_SECRET
cargo run
```

`.env` variables (real environment variables take precedence):

| Variable       | Purpose                                                     |
| -------------- | ----------------------------------------------------------- |
| `DATABASE_URL` | Postgres connection string                                  |
| `BIND_ADDR`    | address:port the server listens on (default `0.0.0.0:8080`) |
| `JWT_SECRET`   | signing secret for session JWTs, at least 32 bytes — generate with `openssl rand -hex 32`. The app refuses to start with a short or example value |
| `TRUST_PROXY`  | `true` if the app is only reachable through a reverse proxy that sets `X-Forwarded-For` (default `false`). Used for login rate limiting |

For a remote database, append `?sslmode=verify-full` to `DATABASE_URL` so the connection
is encrypted and the server is verified. If the server uses a private CA, also add
`&sslrootcert=/path/to/ca.pem`. The default mode silently falls back to plaintext if the
server doesn't offer TLS. (`psql`, used by the scripts, needs `sslrootcert` in either case.)

## Docker

Secrets are not part of the image; pass them at runtime:

```bash
docker build -t rs-analytics .
docker run --env-file .env -p 8080:8080 rs-analytics
```

`--env-file` takes values literally, so don't quote them in `.env`.

Database migrations (`migrations/`) run automatically on startup via
`sqlx::migrate!` (see `src/db.rs`) — no separate migration step needed.

## Creating credentials

**API keys** (for anything that sends events):

```bash
scripts/generate_api_key.sh <name> [DATABASE_URL]
```

Generates a random key, stores its hash in `api_keys`, and prints the raw key once — it
is not recoverable afterwards, so save it immediately. `DATABASE_URL` falls back to the
env var of the same name, then to the value in `.env`, if not passed explicitly.

**Users** (for logging into the query API):

```bash
scripts/create_user.sh <username> [DATABASE_URL]
```

Prompts for a password (hidden input), hashes it with argon2, and stores it in `admin_users`.
Same `DATABASE_URL` fallback as above.

## API reference

### `POST /events` — ingest an event

Requires header `X-Api-Key: <key>`.

```bash
curl -X POST http://localhost:8080/events \
  -H "X-Api-Key: $API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"event_type":"page_view","properties":{"path":"/"}}'
```

Body fields (`NewEvent`):

| Field        | Type             | Required | Notes                               |
| ------------ | ---------------- | -------- | ----------------------------------- |
| `event_type` | string           | yes      | free-form event name                |
| `timestamp`  | RFC3339 datetime | no       | defaults to server-side `now()`     |
| `properties` | JSON object      | no       | arbitrary payload, defaults to `{}` |

Returns the stored `Event` (id, source, event_type, timestamp, properties, received_at).

### `POST /auth/login` — get a session token

```bash
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"..."}'
# => {"token":"<jwt>"}
```

The JWT is valid for 12 hours.

Each client IP gets 10 login attempts per minute, after which the endpoint returns `429`
with a `Retry-After` header. Behind a reverse proxy, set `TRUST_PROXY=true`; otherwise all
clients share one limit.

### `GET /api/events` — query raw events

Requires header `Authorization: Bearer <jwt>`.

```bash
curl http://localhost:8080/api/events \
  -H "Authorization: Bearer $TOKEN"
```

Optional query params (`EventFilter`): `event_type`, `source`, `from`, `to` (RFC3339
datetimes), `limit` (default 100, clamped to 1–1000).

### `GET /api/analytics/summary` — pre-aggregated data

Same auth and filters as `/api/events`, but returns an aggregated shape instead of raw
rows. Only the newest `limit` matching events are aggregated:

```bash
curl http://localhost:8080/api/analytics/summary \
  -H "Authorization: Bearer $TOKEN"
```

```json
{
  "total_events": 42,
  "counts_by_event_type": [{ "event_type": "page_view", "count": 30 }],
  "counts_by_hour": [{ "hour": "2026-07-24T14:00:00Z", "count": 12 }]
}
```

## Integrating into another application

**Sending events from your app:** generate one API key per source app with
`scripts/generate_api_key.sh <app-name>`, then `POST /events` with `X-Api-Key` set to
that key. Any JSON-serializable data can go in `properties`.

Note: the `source` field on stored events is currently hardcoded to `"http"`
(`src/ingest/http.rs`) — all HTTP-ingested events look the same regardless of which key
sent them. If you need to tell sources apart in queries, that's a small follow-up (tag
the event with the API key's name at ingest time).

**Building a dashboard/admin UI against it:**

1. Call `POST /auth/login` once, store the returned JWT.
2. Attach `Authorization: Bearer <token>` to all `/api/*` requests.
3. Use `/api/analytics/summary` for dashboard widgets (counts by type, hourly buckets),
   and `/api/events` when you need the underlying raw events (e.g. a filterable table).
4. Re-login when the JWT expires (12h) — there's no refresh-token flow yet.
