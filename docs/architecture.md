# Architecture

Why Ahlan is shaped the way it is — not a dump of every file.

## Goals

- Teach a real request path: HTTP → domain → DAL → PostgreSQL.
- Keep SQL and HTTP contracts regenerable and reviewable.
- Separate “what the API exposes now” (generated docs) from “why we chose this” (this file and related notes).

## Layout

```text
apps/api/          Axum REST + GraphQL + storefront HTML + OpenAPI UI
apps/worker/       Claims queued import_jobs and creates products
apps/migrate/      Explicit Refinery deploy migrate binary (not API/worker)
apps/admin/        Thin React admin over GraphQL
packages/catalog/  Product + import-job domain (ids, clock, rules)
packages/db/       Only crate that runs SQL (wraps Cornucopia output)
packages/cache/    Redis client + key helpers for storefront pages
db/schema/         Desired tables (Atlas source of truth)
db/migrations/     Atlas-generated migrations (+ atlas.sum)
db/refinery/       Refinery V*__*.sql for deploy execution
db/queries/        Named SQL for Cornucopia
```

## Request paths

```text
REST / GraphQL
  handler or resolver
    -> catalog domain
      -> packages/db (DAL)
        -> db-generated query
          -> PostgreSQL

GET /products/{handle}
  cache GET
    -> (miss) load published product + render HTML
      -> cache SET (best-effort)
        -> HTML response

POST /api/import-jobs
  enqueue queued row
    -> worker claims later
      -> validate file + create products
```

Handlers stay thin: validation of transport shape, mapping to domain calls, DTO/HTML responses. Domain owns business rules. DAL owns SQL.

## Tradeoffs we accepted

| Choice | Why | Cost |
|---|---|---|
| SQL-first (Atlas + Cornucopia) over an ORM | Schema and queries stay reviewable as SQL; Rust types regenerate from queries | Extra generate step; drift until CI/docs catch it |
| Separate `catalog` and `db` crates | Domain tests without HTTP; SQL never leaks into handlers | More packages to navigate |
| Durable import jobs + worker process | Survives API restarts; teaches async work boundaries | Two processes to run locally |
| Redis cache-aside for storefront HTML | Shared cache across processes; DB remains source of truth | Must invalidate on writes; Redis can be down |
| REST + GraphQL together | REST for simple contracts and OpenAPI; GraphQL for admin list/create | Two surfaces to document and keep honest |
| Generated OpenAPI + written docs | Machines see current shape; humans see intent | Must regenerate and check in CI |

## What lives where

| Concern | Owner |
|---|---|
| HTTP routes, DTOs, request ids, tracing spans | `apps/api` |
| Product create / list / publish rules | `packages/catalog` |
| `import_jobs` enqueue / claim / complete / fail | `packages/catalog` + `apps/worker` |
| SQL execution | `packages/db` only |
| Storefront HTML + cache-aside | `apps/api/src/storefront` + `packages/cache` |
| OpenAPI document | utoipa annotations → `docs/generated/openapi.json` |
| GraphQL SDL | schema types → `docs/generated/schema.graphql` |

## Docs split

- **Generated** (`docs/generated/*`, `/docs/scalar`): what endpoints and types exist *now*.
- **Written** (`docs/setup.md`, this file, `docs/commands.md`, `docs/operations.md`, contracts under `docs/`): why, how to run, how to operate.

Do not replace generated contracts with hand-written OpenAPI. Summaries belong in `docs/api.md`.

## Deeper notes

| Topic | Doc |
|---|---|
| Atlas / Cornucopia / DAL | `docs/dal.md` |
| Query file contract | `docs/query-contract.md` |
| GraphQL examples | `docs/graphql.md` |
| Storefront HTML | `docs/storefront-contract.md` |
| Redis cache-aside | `docs/cache-contract.md` |
| Tracing fields | `docs/observability-notes.md` |
| Axum / Tokio runtime | `docs/runtime-notes.md` |
| Admin client choice | `docs/client-choice.md` |
| Deployment prep (build/start/env/health/migrate) | `docs/deployment-prep.md` |
| Docker / runtime process ownership | `docs/docker-contract.md` |
| Hosted Coolify layout / rollback | `docs/deployment.md` |
| ID / time ownership | `docs/id-time-contract.md` |
| CI gate before deploy | `docs/ci-contract.md` |
| Final mentor handoff | `docs/final-handoff.md` |
