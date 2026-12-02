# Chapter 20 — Mentor Walkthrough

Written answers to the mentor questions. Pair with [final-handoff.md](final-handoff.md).
Goal: explain the system without walking line-by-line through source.

---

### Can you explain the system from request to database?

A client hits Axum in `apps/api`. Route constants pick the handler. The handler maps the
HTTP/GraphQL shape into a catalog command (`ProductCatalog` / `ImportJobService`). Catalog
validates, assigns id/timestamps, then calls `packages/db`. The DAL runs a Cornucopia-
generated query against PostgreSQL. The response DTO (or GraphQL type, or storefront HTML)
goes back out. Storefront reads may check Redis first; on miss they load a published product
and cache the HTML. Import jobs are accepted as durable `queued` rows; `apps/worker` claims
them later and creates products through the same catalog/DAL path.

### Can you explain domain ownership?

| Layer | Owns |
|---|---|
| `apps/api` | Transport: routes, DTOs, request ids, tracing, OpenAPI/GraphQL wiring, storefront HTML |
| `apps/worker` | Claiming import jobs, file validation, driving catalog create |
| `packages/catalog` | Product/import rules, IDs, clock, compatibility adapter |
| `packages/db` | Only place that executes SQL |
| `packages/cache` | Redis client + key helpers |
| `apps/migrate` | Explicit Refinery deploy migrations |

Handlers stay thin. Business rules do not live in SQL strings inside handlers.

### Can you explain route/config constants?

HTTP paths live in `apps/api/src/constants.rs` (`routes::*`), not as scattered string
literals in handlers. Env keys for the API (`AHLAN_API_ADDR`, `DATABASE_URL`, `REDIS_URL`)
and defaults (bind address, pool size) live beside them. Worker poll interval uses
`AHLAN_WORKER_POLL_INTERVAL_MS`. Changing a path means changing the constant and the
OpenAPI/GraphQL surface together.

### Can you explain the public error envelope and private root-cause context?

Every failed REST response uses `{ error: { code, message, request_id } }`. Codes include
`validation_failed`, `duplicate_product_handle`, `not_found`, `dependency_unavailable`,
`internal_error`. The matching `x-request-id` header is always set. For `internal_error`,
`AppError` may hold a private `cause` (`rootcause::Report`) that is logged on the server
and never copied into JSON. Proof: `internal_failure_returns_safe_public_error` and
`docs/logs/root-cause-error.log`. GraphQL puts the same codes in `extensions` with
`request_id`.

### Can you explain what request tracing fields are logged and why?

Each request gets a `http_request` span with `request_id`, `method`, `route`, and later
`status`, `latency_ms`, and `error_code` when useful. Domain events add `operation`,
`product_id` / `product_handle`, and elsewhere `job_id` or `cache_key`. Why: join a user
report to one request, filter by endpoint or error class, and measure latency without
logging bodies or secrets. Captures: `docs/logs/success-request.log`,
`docs/logs/failed-request.log`. Guide: `docs/observability-notes.md`.

### Can you explain where UUIDv7 IDs and timestamps are created?

In catalog, before insert. `UuidV7Generator` creates product and import-job ids.
`SystemClock` (or `FixedClock` in tests) supplies `created_at` / `updated_at` /
`published_at`. PostgreSQL does not invent those fields for us; SQL receives them as
parameters. Contract: `docs/id-time-contract.md`.

### Can you explain the Cornucopia-generated DAL?

Named SQL under `db/queries/` is the source of truth. `make cornucopia-generate` writes
typed async bindings into `packages/db/generated` (crate `db-generated`). `packages/db`
wraps those functions so the rest of the workspace never imports generated modules
directly for business logic. Hand-editing generated files is forbidden; CI regenerates and
fails on drift. Schema planning uses Atlas (`db/schema` → `db/migrations`); deploy
execution uses Refinery (`db/refinery` via `apps/migrate`).

### Can you explain Redis cache keys and invalidation?

Key shape: `storefront:product-page:{handle}`, built by `cache::keys`, never inlined.
Cache-aside: GET → on miss render from Postgres → SET with 300s TTL. After product create
or publication update, delete that key. Redis failures on GET/SET/DEL must not fail the
user write or the HTML response; they are logged with `cache_key`. Docs:
`docs/cache-keys.md`, `docs/cache-contract.md`.

### Can you explain worker recovery?

`POST /api/import-jobs` only validates request shape and inserts a `queued` row (202). The
worker polls, claims one job (`queued` → `running`), reads the fixture file, and creates
products. On failure the job becomes `failed` with `attempts` and a safe reason. Requeue
is `failed` → `queued` without wiping `attempts`. After three attempts the worker will not
claim the job again even if someone requeues it. Durable rows mean an API restart does not
lose work.

### Can you explain generated OpenAPI docs vs written docs?

Generated (`docs/generated/openapi.json`, GraphQL SDL, Scalar UI) answers “what exists
right now?” Written docs (`setup`, `architecture`, `commands`, contracts) answer “why,
how to run, how to operate.” CI `make docs-api-check` keeps generated artifacts honest.
Index: `docs/api.md`.

### Can you explain how the deployed API and worker start?

Separate images/binaries. API container runs the `api` binary with `DATABASE_URL`,
`REDIS_URL`, optional `AHLAN_API_ADDR`. Worker runs the `worker` binary with
`DATABASE_URL` (and optional poll interval). Migrations are a one-shot `migrate` image /
`make db-migrate-deploy`, not part of API/worker startup. Admin is a static nginx image
with `VITE_GRAPHQL_URL` baked at build time. Compose for Coolify:
`docker-compose.coolify.yml`. Contracts: `docs/docker-contract.md`,
`docs/deployment-prep.md`.

### Can you explain what CI proves before Coolify deploys?

Format, Clippy, workspace tests against Postgres+Redis, admin production build, generated
OpenAPI/GraphQL freshness, Atlas migrate apply, and Cornucopia staleness. That is the
pre-deploy quality gate. It does not replace Coolify health checks (`GET /health`, admin
HTTP, worker log line). Contract: `docs/ci-contract.md`.

### Can you explain why PRD and ADR exist?

PRD states user-visible behavior and acceptance criteria without requiring Rust reading
(`specs/product-prd.md`, compatibility PRD). ADR records the chosen design and rejected
alternatives so later agents/humans do not re-litigate scope (`specs/compatibility-adr.md`).
Plan and tasks break the ADR into independently verifiable work. Mentor gates: PRD before
ADR, ADR before code.

### Can you explain every AI-assisted diff?

Not as a forensic dump of every chat. The reviewable trail is: PRD/ADR/plan/tasks →
implementation files → tests named in scenarios → docs → `docs/guard-review.md`
dispositions → CI → deployment notes. Any meaningful change should map to a task or
scenario. Guard review is the explicit disposition record for the Chapter 16/17 adapter
slice.

### Can you debug the Coolify deployment from logs and docs?

Yes, using the documented topology. Check service logs: API (config/DB/request traces),
worker (`Import worker started`, job outcomes), migrate (Refinery exit), Postgres/Redis
readiness, admin (static only — GraphQL failures show in browser/network against the API
URL). Typical failures: missing `DATABASE_URL` / `REDIS_URL`, wrong `VITE_GRAPHQL_URL`,
migrate not run before app promote. Playbook: `docs/deployment.md` and
`docs/deployment-prep.md`. Public URL is still the open infrastructure gap for live
mentor clicks.

---

## One-path summary

```text
idea → PRD → ADR → plan.md → tasks.md → implementation
  → tests → docs → guards → CI → Coolify → handoff
```

You are ready when you can narrate that path using the links in `docs/final-handoff.md`.
