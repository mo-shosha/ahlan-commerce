# Setup

Get a working local Ahlan Commerce stack without hunting for hidden commands.

## Prerequisites

| Tool | Why |
|---|---|
| Rust stable (edition 2024 toolchain) | Workspace crates |
| Docker Desktop | PostgreSQL 18 and Redis 7 via Compose |
| [Make](https://www.gnu.org/software/make/) | Documented entry points in the root `Makefile` |
| [Atlas](https://atlasgo.io/) CLI | Apply migrations (`make db-migrate`) |
| [Cornucopia](https://github.com/cornucopia-rs/cornucopia) 1.0+ (`cargo install cornucopia`) | Regenerate SQL bindings after query/schema changes |
| [DeKit](https://dekit.run) (optional) | One-console `make start` for db + redis + api + worker |
| Node.js 20+ (optional) | Admin UI and Playwright e2e |

On Windows, run Make targets from PowerShell or Git Bash. Docker Desktop must be running before any db/redis target.

## First-time bootstrap

From the repository root:

```powershell
# 1. Start PostgreSQL + Redis and wait until healthy
make db-start

# 2. Apply Atlas migrations to ahlan_commerce
make db-migrate

# 3. Run the API (sets DATABASE_URL / REDIS_URL when unset)
make run-api
```

In another terminal, start the import worker if you need background jobs:

```powershell
make run-worker
```

Or start everything under DeKit (db, redis, api, worker):

```powershell
make start   # opens the DeKit console
make stop    # stops tasks; Compose volumes keep data
```

Smoke-check the API:

```powershell
make health
# or
curl --fail http://127.0.0.1:3000/health
```

Open REST docs at `http://127.0.0.1:3000/docs/scalar` once the API is up.

## Default URLs and env

| Env key | Default (via Makefile / code) | Meaning |
|---|---|---|
| `DATABASE_URL` | `postgres://postgres:postgres@localhost:5433/ahlan_commerce` | App database |
| `REDIS_URL` | `redis://127.0.0.1:6379` (via Makefile when unset) | Required by API; unreachable Redis still allows boot without cache |
| `AHLAN_API_ADDR` | `0.0.0.0:3000` | API bind address |
| `AHLAN_DB_PORT` | `5433` | Host port mapped to Postgres |
| `AHLAN_REDIS_PORT` | `6379` | Host port mapped to Redis |
| `AHLAN_WORKER_POLL_INTERVAL_MS` | `2000` | Worker claim interval |

Copy `.env.example` for a commented local template. Deploy-shaped build/start,
health, migration, and process ownership: `docs/deployment-prep.md` and
`docs/docker-contract.md`.

The container uses host port `5433` because native Postgres often owns `5432`.

## Admin UI (optional)

```powershell
make run-api      # already listening on :3000
make run-admin    # Vite on :5173, proxies /graphql
```

Open `http://localhost:5173/products`.

## Tests

```powershell
make db-start     # tests need a live Postgres server URL
make test         # cargo test --workspace
```

Each API/DAL test creates a throwaway schema, applies migrations, then drops it. They do not share tables with a running API process.

## Regenerating data-access code

After changing `db/schema/` or `db/queries/`:

```powershell
atlas migrate diff <name> --env local   # when tables change
make db-migrate
make cornucopia-generate
cargo build
```

See `docs/dal.md` and `docs/manual-schema-change.md` for the Atlas → Cornucopia → DAL flow.

## Regenerating API docs

```powershell
make docs-api         # writes docs/generated/*
make docs-api-check   # fails if generated files drifted
```

See `docs/api.md`.

## Done when

- `make health` succeeds
- `/docs/scalar` loads
- `make test` passes with Postgres up
- A mentor can follow this page without private chat commands
