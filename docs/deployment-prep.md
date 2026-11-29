# Deployment Prep

Turns local Ahlan Commerce assumptions into a reviewable runtime contract before
Coolify (or any host) runs the services.

Contract chain:

```text
local commands → build artifact → env vars → health check → migration command
```

Related: [docker-contract.md](docker-contract.md) (process ownership),
[setup.md](setup.md) (local bootstrap), [operations.md](operations.md) (day-to-day),
[commands.md](commands.md) (Make targets).

## Required runtime processes

| Process | Role | Artifact |
|---|---|---|
| API | REST, GraphQL, storefront HTML, OpenAPI UI | `api` binary (`apps/api`) |
| Worker | Claims `import_jobs`, creates products | `worker` binary (`apps/worker`) |
| Admin frontend | Product list/create UI over GraphQL | Static Vite build (`apps/admin/dist`) |
| PostgreSQL | Source of truth | Managed service / Compose `db` |
| Redis | Storefront HTML cache (API only) | Managed service / Compose `redis` |

API and worker are **separate start commands** even though they share workspace
crates. Do not treat them as one process.

## Build commands

| Artifact | Local build | Container image |
|---|---|---|
| API | `cargo build -p api --release` → `target/release/api` | `docker build -f Dockerfile.api -t ahlan-api .` |
| Worker | `cargo build -p worker --release` → `target/release/worker` | `docker build -f Dockerfile.worker -t ahlan-worker .` |
| Migrate | `cargo build -p migrate --release` → `target/release/migrate` | `docker build -f Dockerfile.migrate -t ahlan-migrate .` |
| Admin | `npm --prefix apps/admin ci` then `npm run build` → `apps/admin/dist` | `docker build -f Dockerfile.admin --build-arg VITE_GRAPHQL_URL=… -t ahlan-admin .` |

Build from committed source only. Do not copy `.env` or production secrets into
images or build contexts (`.dockerignore` excludes `.env*`).

Local convenience (dev, not deploy): `make run-api`, `make run-worker`,
`make run-admin`. Image details: [docker-contract.md](docker-contract.md).

## Start commands

| Process | Local start | Container start | Required before start |
|---|---|---|---|
| API | `./target/release/api` | `docker run … -e DATABASE_URL -e REDIS_URL -p 3000:3000 ahlan-api` | Postgres; set env |
| Worker | `./target/release/worker` | `docker run … -e DATABASE_URL ahlan-worker` | Postgres; set env |
| Migrate | `make db-migrate-deploy` | `docker run … -e DATABASE_URL ahlan-migrate` | Postgres; set `DATABASE_URL` |
| Admin | Serve `apps/admin/dist` | `docker run … -p 8080:80 ahlan-admin` | GraphQL URL baked or proxied |
| PostgreSQL | `docker compose up -d db` | Host-managed / Compose | — |
| Redis | `docker compose up -d redis` | Host-managed / Compose | Cache only; API boots without it |

Makefile local runners export `DATABASE_URL` / `REDIS_URL` when unset. Hosted
starts must set required vars explicitly — do not rely on Makefile defaults.

## Health check

| Check | Command / URL | Meaning |
|---|---|---|
| API process up | `GET /health` → `{"status":"ok"}` | Process accepted HTTP; **does not** probe Postgres or Redis |
| Local Make | `make health` → `curl --fail http://localhost:3000/health` | Same endpoint on default bind |
| Postgres | `make db-health` / `pg_isready` | Compose / ops only |
| Redis | `make redis-health` / `redis-cli ping` | Compose / ops only |

Wire the platform health probe to `GET /health` on the API service. Worker has
no HTTP health endpoint; use process supervision / logs (`Import worker started`).

## Migration command

Atlas plans. Refinery executes for deploy-shaped flows. Do **not** run both apply
tools against the same database lifecycle for the same schema changes.

| Context | Command | Owner | History table |
|---|---|---|---|
| Schema planning / diff | `atlas migrate diff <name> --env local` | Atlas (`db/schema/` → `db/migrations/`) | — (writes SQL + `atlas.sum`) |
| Local Atlas apply (optional) | `make db-migrate` → `atlas migrate apply --env local` | Atlas | `atlas_schema_revisions` |
| **Deploy execution** | `make db-migrate-deploy` → `cargo run -p migrate` | Refinery (`db/refinery/`) | `refinery_schema_history` |

### Atlas vs Refinery (one minute)

- **Atlas** answers “what SQL should change?” (`diff` against desired schema).
- **Refinery** answers “did that SQL run successfully, in order, on this database?”
- A clean Atlas diff can still fail at execution (ordering, partial history, object already exists).

### Refinery directory and naming

| Path | Convention |
|---|---|
| `db/refinery/` | Deploy execution SQL only |
| File names | `V{version}__{name}.sql` (exact Refinery format) |
| Current files | `V1__initial_products.sql`, `V2__import_jobs.sql` |

SQL bodies mirror Atlas outputs under `db/migrations/`. After a new
`atlas migrate diff`, copy the new SQL into the next `V{n}__…sql` under
`db/refinery/`, rebuild/run the migrate binary, and do **not** also
`atlas migrate apply` on that same deploy database.

### Deploy migrate command

```powershell
# DATABASE_URL is required. Prefer an explicit URL for deploy verification.
$env:DATABASE_URL = "postgres://postgres:postgres@localhost:5433/ahlan_commerce_refinery_verify"
make db-migrate-deploy
```

Raw equivalent: `cargo run -p migrate --bin migrate`.

Missing/empty `DATABASE_URL` → non-zero exit and `migrate: DATABASE_URL must be set…`.
SQL/execution failure → non-zero exit and `migrate: Refinery migration failed: …`.

Expected success log lines include embedded migration names, then either
`migration applied` per new version or `no new migrations applied (already up to date)`,
then `Refinery schema history` entries.

### Safe local verification

1. Start Postgres (`make db-start`); do **not** drop `ahlan_commerce` app data.
2. Create a disposable DB, e.g. `ahlan_commerce_refinery_verify`.
3. Point `DATABASE_URL` at that DB; run `make db-migrate-deploy` (clean apply).
4. Run again (idempotent; no second apply of V1/V2).
5. Inspect `refinery_schema_history` (`version`, `name`, `applied_on`, `checksum`) in that DB only.
6. For failure drills, use another disposable DB (e.g. pre-create a conflicting
   `products` table) and confirm non-zero exit — never on the shared app DB.

Migrations are **not** owned by the API or worker process at startup.

## Environment variables

### Process env (what the apps read)

| Name | API | Worker | Admin | Migrate | Required? | Secret? | Default in code |
|---|---|---|---|---|---|---|---|
| `DATABASE_URL` | yes | yes | no | yes | **Required** | yes | none — missing/empty → clear error |
| `REDIS_URL` | yes | no | no | no | **Required** (API) | yes if passworded | none — missing/empty → clear error |
| `AHLAN_API_ADDR` | yes | no | no | no | Optional | no | `0.0.0.0:3000` |
| `AHLAN_WORKER_POLL_INTERVAL_MS` | no | yes | no | no | Optional | no | `2000` |
| `VITE_GRAPHQL_URL` | no | no | **build-time** | no | Optional | no | `'/graphql'` (relative) |
| `RUST_LOG` | yes | yes | no | yes | Optional | no | filter `info` if unset |

Startup / migrate behavior:

- Missing `DATABASE_URL` (API/worker) → panic `invalid configuration: DATABASE_URL must be set…`
- Missing `REDIS_URL` (API) → panic `invalid configuration: REDIS_URL must be set…`
- Missing `DATABASE_URL` (migrate binary) → exit 1 with `migrate: DATABASE_URL must be set…`
- Postgres unreachable (API/worker) → panic `failed to connect to PostgreSQL: …`
- Unreachable Redis after URL is set → API warns and continues without cache
- Invalid `AHLAN_API_ADDR` or non-positive poll interval → clear `ConfigError` panic

Local Make still exports `DATABASE_URL` / `REDIS_URL` when unset so `make run-api` works;
hosted starts must set them explicitly.

### Deploy-shaped example values

Placeholders only — never commit real production secrets:

```text
AHLAN_API_ADDR=0.0.0.0:3000
DATABASE_URL=postgres://user:password@postgres:5432/ahlan_commerce
REDIS_URL=redis://redis:6379
VITE_GRAPHQL_URL=https://api.example.com/graphql
```

Curriculum labels sometimes use `API_BIND_ADDR` and `ADMIN_PUBLIC_API_URL`. This
repo’s processes read `AHLAN_API_ADDR` and `VITE_GRAPHQL_URL` instead. Map host
UI fields to those keys.

### Tooling-only (not app process env)

| Name | Used by | Notes |
|---|---|---|
| `AHLAN_DB_PORT` / `AHLAN_REDIS_PORT` | Compose / Makefile | Local host port maps |
| `POSTGRES_USER` / `POSTGRES_PASSWORD` / `POSTGRES_DB` | Compose `db` image | Local Compose credentials — **not** production secrets |
| `CORNUCOPIA_SERVER_URL` | `make cornucopia-generate` | Dev codegen only |
| `CI` | Admin Playwright | Test runner only |

Local Compose credentials (`postgres` / `postgres`, unauthenticated Redis on
`127.0.0.1`) must never be reused as production secrets. See `.env.example`.

## Independent restart

| Service | Restart independently? | Impact while down |
|---|---|---|
| API | Yes | HTTP/GraphQL/storefront unavailable; worker can still drain queued jobs |
| Worker | Yes | New imports stay `queued`; API still serves catalog |
| Admin static host | Yes | Admin UI unavailable; API/worker unchanged |
| PostgreSQL | No soft restart for apps | API and worker fail or cannot serve data; restart apps after DB is healthy |
| Redis | Yes | Storefront cache misses; HTML still served from Postgres |

## Failures to expect

| Symptom | Cause | Action |
|---|---|---|
| `invalid configuration: DATABASE_URL must be set…` | Required var missing | Set `DATABASE_URL` on API and worker |
| `failed to connect to PostgreSQL` | Bad URL or DB down | Fix URL; wait for Postgres |
| `invalid configuration: REDIS_URL must be set…` | Required API var missing | Set `REDIS_URL` (Makefile exports a local default) |
| API up but stale/missing cache | Redis down or wrong `REDIS_URL` | Fix Redis for shared cache; HTML still comes from Postgres |
| `migrate: Refinery migration failed…` | Execution error (SQL/order/history) | Fix SQL or DB state; distinguish from Atlas planning |
| Admin GraphQL errors | Wrong `VITE_GRAPHQL_URL` or API down | Rebuild admin or fix proxy; start API |

## Done when

- Every required runtime process is named above
- Build, start, health, and migration commands are explicit
- Env vars list which service needs each key
- Mentors can review deployment without relying on host UI clicks alone
