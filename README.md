# ahlan-commerce

> A small learning project that teaches practical software engineering concepts through building an e-commerce application step by step.

## Layout

```text
apps/api/          HTTP transport: routes, config, DTOs, thin handlers, DB pool setup
apps/worker/       Background import worker: claims queued jobs and imports products
apps/admin/        React admin UI: TanStack Router, TanStack Query, thin GraphQL client
packages/catalog/  Product domain: product flows, import jobs, UUIDv7 IDs, clock boundary
packages/db/       Data access layer: the only code that runs SQL (wraps generated queries)
packages/db/generated/  Cornucopia output (crate db-generated); never edit by hand
db/schema/         Desired schema (source of truth for Atlas)
db/migrations/     Atlas-generated migrations
db/queries/        Named SQL queries (source of truth for Cornucopia)
db/docker-init/    One-time init scripts for the PostgreSQL container
fixtures/          Sample JSON: native worker import + external compatibility input
```

Request flow:

```text
route constant -> handler -> catalog domain function -> db (DAL) -> generated query -> PostgreSQL
                                                     -> response DTO

GET /products/{handle} -> cache GET -> (miss) context + HTML render -> cache SET -> HTML

POST /api/import-jobs -> enqueue queued job row -> worker claims later -> create products

POST /graphql  -> GraphQL schema -> resolver -> catalog domain -> db (DAL)
```

See `docs/setup.md` to run the project, `docs/architecture.md` for why it is
shaped this way, `docs/commands.md` / `docs/operations.md` for day-to-day
commands, and `docs/api.md` for generated OpenAPI + GraphQL docs (`make docs-api`,
UI at `/docs/scalar`). Deeper notes: `docs/dal.md`, `docs/query-contract.md`,
`docs/graphql.md`, `docs/client-choice.md`, `docs/storefront-contract.md`,
`docs/cache-contract.md`.

**Chapter 20 mentor packet:** start at [`docs/final-handoff.md`](docs/final-handoff.md)
(checklist + walkthrough linked from there).

## Database

Products live in PostgreSQL 18, running in Docker (`docker-compose.yml`). The container
creates two databases on first start: `ahlan_commerce` for the app and
`ahlan_commerce_atlas_dev`, an empty scratch database Atlas uses to plan migrations.
Data survives restarts in the `db-data` volume.

```powershell
$env:DATABASE_URL = "postgres://postgres:postgres@localhost:5433/ahlan_commerce"
docker compose up -d --wait            # make db-start
atlas migrate apply --env local        # make db-migrate
```

The container listens on host port `5433` because `5432` is used by the native
PostgreSQL service. Set `AHLAN_DB_PORT` before `docker compose up` to pick another port.

Open a `psql` shell inside the container with `docker compose exec db psql -U postgres -d ahlan_commerce`.
Run `docker compose down` to stop the container and keep its data. Run `docker compose down -v`
to delete the data too; the next `up` starts with empty databases again.

See `docs/manual-schema-change.md` for how schema changes flow through Atlas.
REST OpenAPI lives in `docs/generated/openapi.json` (regenerate with `make docs-api`).

## Run

Start PostgreSQL and the API together under [DeKit](https://dekit.run):

```powershell
make start   # opens the DeKit console with PostgreSQL, API, and import worker tasks
make stop    # stops them; the database container and its data are kept
```

The API and worker tasks start only once PostgreSQL accepts connections. See
`docs/commands.md` for the individual targets.

To run the API or worker on its own instead:

```powershell
$env:DATABASE_URL = "postgres://postgres:postgres@localhost:5433/ahlan_commerce"
cargo run -p api
cargo run -p worker
```

Enqueue a fixture import (API must be running; worker picks it up):

```powershell
curl -X POST http://localhost:3000/api/import-jobs `
  -H "content-type: application/json" `
  -d '{"input_path":"fixtures/products-import.json"}'
```

Compatibility fixture (external shape → native create input via adapter; not a public API clone):

| File | Role |
|---|---|
| `fixtures/products-import.json` | Native-shaped bulk import for the worker |
| `fixtures/external-product.json` | One external product (`name`, `slug`, `price`, `stock`, `is_visible`) for adapter tests |

Mapping: `name`→`title`, `slug`→`handle`, `price`→`price_cents`, `stock`→`inventory_quantity`, `is_visible`→`published`. The external payload has no `description`; native `description` is `None`. See `packages/catalog/src/compatibility.rs`.

Configuration is read once at startup:

| Env key | Default | Meaning |
|---|---|---|
| `AHLAN_API_ADDR` | `0.0.0.0:3000` | Address the API binds to |
| `DATABASE_URL` | required | PostgreSQL connection URL |
| `REDIS_URL` | required (Makefile supplies local default) | Storefront cache (API) |
| `AHLAN_WORKER_POLL_INTERVAL_MS` | `2000` | How often the worker looks for queued jobs |

Template: `.env.example`. Deploy build/start/health/migrate contract:
`docs/deployment-prep.md`, `docs/docker-contract.md`. CI: `.github/workflows/ci.yml`.

The API connects at startup and fails fast if PostgreSQL is unreachable. One
connection pool (max 5 connections, 3 s acquire timeout) is shared through `AppState`.

## Test

API tests need `DATABASE_URL` too, and the database container must be running. Each
test creates its own throwaway schema, applies the files in `db/migrations/` to it, and
drops it afterwards, so tests never touch the `products` table the running API uses.

```powershell
cargo test --workspace
```
