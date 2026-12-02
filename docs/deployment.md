# Deployment Notes

Hosted deployment notes for Ahlan Commerce with a separate Coolify-oriented
Compose stack. This document complements:

- [deployment-prep.md](deployment-prep.md) for runtime ownership and env
- [docker-contract.md](docker-contract.md) for image responsibilities
- [commands.md](commands.md) for local/CI commands

## Service Topology

```text
GitHub repo
  -> Coolify build from repository root
  -> postgres (stateful)
  -> redis (stateful)
  -> migrate (one-shot, manual / pre-deploy)
  -> api (public)
  -> worker (internal)
  -> admin (public)
```

Runtime roles:

- `postgres`: source of truth for product/import-job data
- `redis`: storefront HTML cache used by the API
- `migrate`: explicit Refinery schema execution; not part of steady-state app runtime
- `api`: REST, GraphQL, storefront HTML, `/health`, Scalar docs
- `worker`: background importer; no HTTP endpoint
- `admin`: static React/Vite build served by nginx

## Compose For Coolify

File: `docker-compose.coolify.yml`

This file is separate from the local development `docker-compose.yml`.

- Local dev compose remains `db` + `redis` only.
- Coolify compose adds `api`, `worker`, `admin`, and an explicit `migrate` service.
- Inter-container communication uses Compose service hostnames (`postgres`, `redis`).
- PostgreSQL and Redis are not published publicly.
- Only `api` and `admin` expose container ports intended for a reverse proxy.

### Recommended Coolify mapping

Use `docker-compose.coolify.yml` as the application Compose resource.

Public services:

- `api` on container port `3000`
- `admin` on container port `80`

Internal-only services:

- `postgres`
- `redis`
- `worker`
- `migrate`

Persistent volumes:

- `postgres-data`
- `redis-data`

## Required Environment Variables

Verified from source code:

| Name | Service(s) | Required | Notes |
|---|---|---|---|
| `POSTGRES_DB` | `postgres` | yes | Container init only |
| `POSTGRES_USER` | `postgres` | yes | Container init only |
| `POSTGRES_PASSWORD` | `postgres` | yes | Secret |
| `REDIS_PASSWORD` | `redis` | yes | Secret |
| `DATABASE_URL` | `api`, `worker`, `migrate` | yes | Secret; app/migrate fail if missing |
| `REDIS_URL` | `api` | yes | Secret if Redis is passworded |
| `AHLAN_API_ADDR` | `api` | optional | Defaults to `0.0.0.0:3000` |
| `AHLAN_WORKER_POLL_INTERVAL_MS` | `worker` | optional | Defaults to `2000`; must be positive |
| `RUST_LOG` | `api`, `worker`, `migrate` | optional | Defaults to `info` in tracing setup |
| `VITE_GRAPHQL_URL` | `admin` build arg | effectively yes for split-host deploys | Public build-time value, not a secret |

Example placeholder values live in `.env.coolify.example`.

## Admin -> API Routing

Important current behavior from source:

- Admin frontend uses `import.meta.env.VITE_GRAPHQL_URL ?? '/graphql'`.
- Admin nginx serves static files only and does **not** proxy `/graphql`.
- Vite dev/preview proxy exists only for local development.

That means:

- For a separate public admin host, build the admin image with
  `VITE_GRAPHQL_URL=https://api.example.com/graphql`.
- Using relative `/graphql` in production only works if an external reverse proxy
  outside this repo routes the same host's `/graphql` path to the API.

This repository does not currently implement that production proxy rule inside the
admin container.

## Health Checks

Source-verified behavior:

- `GET /health` on the API returns `{"status":"ok"}`.
- It proves the API process accepted HTTP.
- It does **not** prove PostgreSQL or Redis connectivity.

Configured health checks in `docker-compose.coolify.yml`:

- `postgres`: `pg_isready`
- `redis`: `redis-cli ... ping`
- `api`: `curl http://127.0.0.1:3000/health`
- `admin`: `wget http://127.0.0.1/`
- `worker`: no HTTP health endpoint; inspect logs / process state instead
- `migrate`: one-shot exit code only

## Database Migrations

Migrations are intentionally separate from API/worker startup.

### Exact migration command

From the repository root:

```powershell
docker compose --env-file .env.coolify.example --profile ops -f docker-compose.coolify.yml run --rm migrate
```

In Coolify, use the same `migrate` service image/environment and run it explicitly
before promoting a new app version.

Equivalent container command:

```text
migrate
```

Required env:

- `DATABASE_URL`
- optional `RUST_LOG`

### Safe operational approach

Recommended sequence for a new release:

1. Ensure `postgres` is healthy.
2. Run the `migrate` service once against the target production database.
3. Confirm it exits `0`.
4. Deploy/redeploy `api`, `worker`, and `admin`.

If Coolify offers a pre-deployment hook/command for the same environment, point it
at the dedicated `migrate` image/command. Do not move this logic into API or worker
startup.

## Logs And Debugging

Check logs by service:

- `api`: startup config failures, DB connect failures, request traces
- `worker`: look for `Import worker started` and import job outcomes
- `migrate`: Refinery apply output / failure details
- `postgres`: readiness / storage issues
- `redis`: auth, memory, or persistence issues
- `admin`: container liveness only; GraphQL issues usually surface in browser/network logs

Typical failures:

- Missing `DATABASE_URL` -> API/worker panic or migrate exit 1
- Missing `REDIS_URL` -> API panic at startup
- Bad `VITE_GRAPHQL_URL` -> admin requests fail against GraphQL
- DB unreachable -> API/worker panic `failed to connect to PostgreSQL: ...`

## Redeploy And Rollback

Redeploy:

1. Update image/build source in Coolify.
2. Run the `migrate` service if schema changed.
3. Redeploy `api`, `worker`, and `admin`.

Rollback:

1. Redeploy the previous git commit / image revision for `api`, `worker`, and `admin`.
2. Do **not** assume schema rollback is automatic.
3. Refinery migrations are forward-only in normal operation; if schema rollback is
   required, create an explicit corrective migration and run `migrate` again.

Restart boundaries:

- `api`, `worker`, and `admin` can restart independently.
- `postgres` restart disrupts both `api` and `worker`.
- `redis` restart degrades cache only; API can continue without cache after startup.

## Validation

Useful validation commands from the repo root:

```powershell
docker compose --env-file .env.coolify.example -f docker-compose.coolify.yml config
docker compose --env-file .env.coolify.example --profile ops -f docker-compose.coolify.yml config
docker build -f Dockerfile.api -t ahlan-api .
docker build -f Dockerfile.worker -t ahlan-worker .
docker build -f Dockerfile.migrate -t ahlan-migrate .
docker build -f Dockerfile.admin --build-arg VITE_GRAPHQL_URL=https://api.example.com/graphql -t ahlan-admin .
```

## Public URLs (handoff status)

As of the Chapter 20 handoff packet, no stable public API/admin hostname is recorded
here yet. After Coolify publishes hosts, add them in this section and update
[e2e-evidence.md](e2e-evidence.md) / [final-handoff.md](final-handoff.md).

## Manual Coolify Steps

1. Create/import the Compose resource using `docker-compose.coolify.yml`.
2. Set real values for env vars from `.env.coolify.example`.
3. Mark only `api` and `admin` as public.
4. Route public domains to:
   - `api` -> port `3000`
   - `admin` -> port `80`
5. Run `migrate` before deploying schema-dependent application changes.
6. Verify:
   - admin host opens
   - API host responds on `/health`
   - worker logs show `Import worker started`
