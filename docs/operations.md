# Operations

Day-to-day run, watch, and recover steps for local Ahlan Commerce.

## Bring the stack up

Preferred (one console):

```powershell
make start    # DeKit: PostgreSQL, Redis, API, worker
```

Manual pieces:

```powershell
make db-start
make db-migrate
make run-api      # terminal 1
make run-worker   # terminal 2
```

Stop DeKit tasks with `make stop`. Compose volumes keep Postgres and Redis data.

## Health checks

| Check | Command / URL |
|---|---|
| Postgres accepts connections | `make db-health` |
| Redis answers `PING` | `make redis-health` |
| API process up | `make health` → `GET /health` |
| REST docs UI | `http://127.0.0.1:3000/docs/scalar` |

The API **fails fast at startup** if `DATABASE_URL` is missing or Postgres is unreachable. If Redis is later unreachable, cache helpers log and fall back; storefront HTML still comes from PostgreSQL.

## Migrations and query codegen

```powershell
# Table change
# 1. Edit db/schema/*.sql
atlas migrate diff <name> --env local
make db-migrate
make cornucopia-generate
cargo build

# Query-only change
# 1. Edit db/queries/**/*.sql
make cornucopia-generate
cargo build
```

Commit migrations, query SQL, and `packages/db/generated/` together. See `docs/dal.md`.

## Import jobs

Enqueue (API must be running; worker must be running to process):

```powershell
curl -X POST http://127.0.0.1:3000/api/import-jobs `
  -H "content-type: application/json" `
  -d '{"input_path":"fixtures/products-import.json"}'
```

`202` means **queued**, not imported. Watch worker logs for `job_id`, `attempt`, and `status`. After three failed attempts the worker stops claiming the job.

## Cache and storefront

- Key: `storefront:product-page:{handle}` (see `docs/cache-keys.md`).
- Product create and publication update delete that key so stale HTML is not served.
- TTL (300s) is a safety net, not the primary freshness mechanism.
- Redis down → correct HTML from Postgres; missing/unpublished → `404`.

## Observability

- Every request gets a `request_id` (also `x-request-id` and error bodies).
- HTTP span fields: `method`, `route`, `status`, `latency_ms`, `error_code`.
- Filter with `RUST_LOG` (see `apps/api` / `apps/worker` tracing init).
- Details: `docs/observability-notes.md`.

## API documentation freshness

```powershell
make docs-api         # regenerate OpenAPI + GraphQL SDL
make docs-api-check   # CI uses this; fails on stale generated files
```

After changing REST handlers (utoipa) or GraphQL types, regenerate and commit `docs/generated/` (and `apps/api/schema.graphql`).

## Common failures

| Symptom | Likely cause | Fix |
|---|---|---|
| API exits on boot | Postgres down or bad `DATABASE_URL` | `make db-start`, check port `5433` |
| `make db-migrate` fails | Atlas missing or DB not up | Install Atlas; `make db-health` |
| Import stays `queued` | Worker not running | `make run-worker` or `make start` |
| Stale storefront HTML | Cache not invalidated (should be automatic on writes) | Confirm write path; `DEL` key in Redis if debugging |
| `make docs-api-check` fails | Generated docs not regenerated | `make docs-api` and commit |
| Admin GraphQL errors | API not on `:3000` | `make run-api`; Vite proxies `/graphql` |

## What not to do in ops

- Do not hand-edit `docs/generated/openapi.json` or `docs/generated/schema.graphql`.
- Do not hand-edit `packages/db/generated/`.
- Do not treat Redis as source of truth.
- Do not treat `202` on import-jobs as “products exist”.
