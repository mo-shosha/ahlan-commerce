
# Project Commands

This document describes the common development commands available in the project.

| Target | Description | Raw Command |
|---|---|---|
| `make start` | Starts PostgreSQL and the API under DeKit and opens its console. | `dekit up` then `dekit attach` |
| `make stop` | Stops every DeKit task and the DeKit runner (this stops the database container too). | `dekit down` |
| `make run-api` | Runs the API server. | `cargo run -p api` |
| `make run-worker` | Runs the product import worker. | `cargo run -p worker` |
| `make run-admin` | Runs the React admin UI (Vite). API must already be on port 3000. | `npm --prefix apps/admin run dev` |
| `make test` | Runs all workspace unit **and** integration tests (needs Postgres via `DATABASE_URL`; Redis optional for cache coverage). | `cargo test --workspace` |
| `make test-admin-e2e` | Playwright e2e for admin create/list (API on port 3000). | `npm --prefix apps/admin run test:e2e` |
| `make lint` | Checks Rust formatting. | `cargo fmt --all -- --check` |
| `make clippy` | Rust lint across the workspace. | `cargo clippy --workspace --all-targets` |
| `make admin-build` | Admin typecheck + production Vite build. | `npm --prefix apps/admin ci` then `npm --prefix apps/admin run build` |
| `make db-start` | Starts Compose services (PostgreSQL and Redis) and waits until they are healthy. | `docker compose up -d --wait` |
| `make db-run` | Starts PostgreSQL in the background, then follows its logs in the foreground. DeKit runs this as the `db` task. | `docker compose up --detach db` then `docker compose logs --follow db` |
| `make db-health` | Exits with 0 only when PostgreSQL accepts connections. | `docker compose exec -T db pg_isready --host=127.0.0.1 --username=postgres --dbname=ahlan_commerce` |
| `make db-stop` | Stops the PostgreSQL container. The container and the `db-data` volume are kept. | `docker compose stop db` |
| `make db-migrate` | Applies pending Atlas migrations to the local database (planning/local apply). | `atlas migrate apply --env local` |
| `make db-migrate-deploy` | Deploy-shaped Refinery execution against `DATABASE_URL` (`db/refinery/`). | `cargo run -p migrate` |
| `make cornucopia-generate` | Regenerates `packages/db/generated/` from `db/queries/`, checked against a temporary database built from `db/migrations/`. Safe to rerun. | `cornucopia fresh --url <server> --queries-path db/queries --destination packages/db/generated --sync false --async true db/migrations/*.sql` |
| `make redis-start` | Starts Redis and waits until it answers `PING`. | `docker compose up -d --wait redis` |
| `make redis-run` | Starts Redis in the background, then follows its logs. DeKit runs this as the `redis` task. | `docker compose up --detach redis` then `docker compose logs --follow redis` |
| `make redis-health` | Exits with 0 only when Redis answers `PING` successfully (`PONG`). | `docker compose exec -T redis redis-cli ping` |
| `make redis-stop` | Stops the Redis container. The container and the `redis-data` volume are kept. | `docker compose stop redis` |
| `make health` | Checks whether the API health endpoint responds successfully. | `curl --fail http://localhost:3000/health` |
| `make docs-api` | Regenerates `docs/generated/openapi.json`, `docs/generated/schema.graphql`, and `apps/api/schema.graphql` from the current Rust API. | `cargo run -p api --bin export_docs` |
| `make docs-api-check` | Fails if those generated artifacts are stale (used in CI). | `cargo run -p api --bin export_docs -- --check` |

Deploy-shaped container builds (repo root context; see `docs/docker-contract.md`):

| Image | Build |
|---|---|
| API | `docker build -f Dockerfile.api -t ahlan-api .` |
| Worker | `docker build -f Dockerfile.worker -t ahlan-worker .` |
| Migrate | `docker build -f Dockerfile.migrate -t ahlan-migrate .` |
| Admin | `docker build -f Dockerfile.admin --build-arg VITE_GRAPHQL_URL=/graphql -t ahlan-admin .` |

GraphQL examples (query and create mutation) are in `docs/graphql.md`.
API doc index (Scalar UI, generated paths): `docs/api.md`.
Setup / architecture / operations: `docs/setup.md`, `docs/architecture.md`, `docs/operations.md`.
## CI checks (GitHub Actions)

Workflow: `.github/workflows/ci.yml`. Required checks match the Chapter 19 CI contract:

| Check | Command |
|---|---|
| Format | `cargo fmt --all -- --check` (`make lint`) |
| Clippy | `cargo clippy --workspace --all-targets` (`make clippy`) |
| Unit + integration tests | `cargo test --workspace` (`make test`; Postgres + Redis services in CI) |
| Frontend build | `npm ci` + `npm run build` in `apps/admin` (`make admin-build`) |
| Generated docs | `make docs-api-check` |
| Atlas migrations | `atlas migrate apply --env local` (`make db-migrate`) against CI Postgres |
| Cornucopia staleness | `make cornucopia-generate` then `git diff --exit-code -- packages/db/generated` |

Atlas runs in CI with a Postgres service (not the manual-fallback path). Deploy schema
execution on Coolify still uses Refinery (`make db-migrate-deploy` / migrate image).

## Notes

- Docker Desktop must be running before `make start`, `make db-start`, `make db-run`, or `make redis-run`.
- PostgreSQL must be running before starting the API. `make start` handles this: DeKit starts
  the API only after `make db-health` and `make redis-health` succeed.
- The API still starts if Redis later becomes unreachable; cache helpers fall back safely.
- The Makefile sets `DATABASE_URL` to `postgres://postgres:postgres@localhost:5433/ahlan_commerce`
  when it is not already set, and builds the port from `AHLAN_DB_PORT` (default `5433`).
  Set either variable to override it.
- The Makefile sets `REDIS_URL` to `redis://127.0.0.1:6379` when unset, using
  `AHLAN_REDIS_PORT` (default `6379`) for the host port.
- Atlas must be installed before running database migrations.
- Cornucopia (`cargo install cornucopia`, 1.0+) must be installed, and PostgreSQL running,
  before `make cornucopia-generate`. Set `CORNUCOPIA_SERVER_URL` to use another server.
- The API must be running before executing the health check.
- The admin UI (`make run-admin` or `apps/admin` e2e) expects GraphQL at
  `http://127.0.0.1:3000/graphql`. Vite proxies `/graphql` in dev and preview.
- After changing REST (`utoipa`) or GraphQL types, run `make docs-api` and commit
  the regenerated files. CI runs `make docs-api-check` and fails on drift.
- OpenAPI UI while the API is running: `http://127.0.0.1:3000/docs/scalar`.

## Running with DeKit

`dekit.yaml` at the repository root defines four tasks:

| Task | Command | Ready when |
|---|---|---|
| `db` (PostgreSQL) | `make db-run` | `make db-health` exits with 0 |
| `redis` (Redis) | `make redis-run` | `make redis-health` exits with 0 |
| `api` (Axum API) | `make run-api` | `GET http://localhost:3000/health` answers 2xx |
| `worker` (import worker) | `make run-worker` | log contains `Import worker started` |

`api` and `worker` depend on `db` and `redis`, so DeKit waits for PostgreSQL and Redis
before running them. Stopping the `db` or `redis` task runs the matching `make *-stop`
target, which stops that container. The `docker compose logs --follow` process then
exits by itself.

In the console, `q` asks how to quit: press `q` again to stop everything (like `make stop`)
or `d` to detach and leave the tasks running. Run `make start` again to reattach.

