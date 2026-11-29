# Docker / Runtime Contract

Who owns build, start, health, migrations, and env for each Ahlan Commerce
process. Use with [deployment-prep.md](deployment-prep.md).

Coolify (or Compose, or systemd) can schedule containers. This document states
what each service **means** so deployment stays a reviewable engineering
artifact.

## Process ownership

| Concern | Owner | Not owned by |
|---|---|---|
| HTTP API, GraphQL, storefront, `/health` | **API** process | Worker, admin |
| Import job claim/execute | **Worker** process | API (API only enqueues) |
| Admin UI assets | **Admin** static build + file host | API binary |
| Schema planning / diff | **Atlas** (`atlas migrate diff`, optional `make db-migrate`) | API/worker startup |
| Deploy schema execution | **Refinery** (`make db-migrate-deploy` / `migrate` binary) | API/worker startup |
| Product data durability | **PostgreSQL** | Redis |
| Storefront HTML cache | **Redis** via API | Worker |

## Dockerfile expectations

Committed Dockerfiles (build context = **repository root**):

| File | Image role | Default command |
|---|---|---|
| `Dockerfile.api` | API HTTP process | `api` |
| `Dockerfile.worker` | Import worker | `worker` |
| `Dockerfile.migrate` | One-shot Refinery migrate | `migrate` |
| `Dockerfile.admin` | Admin static UI (nginx) | `nginx` |

Rules:

1. **Build from committed source only** — context is the git tree (see `.dockerignore`).
2. **Do not bake secrets into images** — no `DATABASE_URL`, Redis passwords, or
   `.env` in layers. Inject at runtime. Admin may bake `VITE_GRAPHQL_URL` at
   **image build** (public GraphQL URL, not a DB secret).
3. **Fail startup when required env vars are missing** — API requires
   `DATABASE_URL` and `REDIS_URL`; worker requires `DATABASE_URL`; migrate
   requires `DATABASE_URL`.
4. **Keep API and worker starts explicit** — separate Dockerfiles and commands
   even though they share the Cargo workspace.

### Build commands

```powershell
docker build -f Dockerfile.api -t ahlan-api .
docker build -f Dockerfile.worker -t ahlan-worker .
docker build -f Dockerfile.migrate -t ahlan-migrate .
docker build -f Dockerfile.admin --build-arg VITE_GRAPHQL_URL=https://api.example.com/graphql -t ahlan-admin .
```

### Run shapes (secrets via `-e` / platform env — never in the Dockerfile)

```powershell
docker run --rm -e DATABASE_URL=... -e REDIS_URL=... -e AHLAN_API_ADDR=0.0.0.0:3000 -p 3000:3000 ahlan-api
docker run --rm -e DATABASE_URL=... ahlan-worker
docker run --rm -e DATABASE_URL=... ahlan-migrate
docker run --rm -p 8080:80 ahlan-admin
```

| Image | Health |
|---|---|
| `ahlan-api` | `GET /health` |
| `ahlan-worker` | process / log (`Import worker started`) |
| `ahlan-migrate` | exit code of the one-shot job |
| `ahlan-admin` | HTTP on port 80 |
| Postgres / Redis | Compose / managed (`pg_isready`, `PING`) |

Local Compose today (`docker-compose.yml`) still starts **only** `db` and `redis`.
App images above are for hosted/deploy-shaped runs (e.g. Coolify), not required
for `make start`.

## Env var ownership

| Variable | Inject into |
|---|---|
| `DATABASE_URL` | API, worker, Atlas apply, Refinery migrate binary |
| `REDIS_URL` | API only |
| `AHLAN_API_ADDR` | API only |
| `AHLAN_WORKER_POLL_INTERVAL_MS` | Worker only |
| `VITE_GRAPHQL_URL` | Admin **build** environment |
| `RUST_LOG` | API and/or worker (optional) |

Full table and defaults: [deployment-prep.md](deployment-prep.md).

## Restart boundaries

- Restart **API** without worker: imports stop being accepted over HTTP if API
  is down; already-queued jobs can still run if worker stays up.
- Restart **worker** without API: catalog HTTP stays up; queue depth can grow.
- Restart **Redis** without API recreate: API keeps serving; cache cold.
- Restart **Postgres**: bounce API and worker after it is healthy; they connect
  at process start and fail fast if the DB is missing.

## Mentor checklist

- [ ] Can point to the API start command and health URL
- [ ] Can point to the worker start command
- [ ] Can point to the admin build command and how GraphQL is reached
- [ ] Can name which process needs `DATABASE_URL` vs `REDIS_URL`
- [ ] Can name deploy migrate (`make db-migrate-deploy`) vs Atlas planning (`atlas migrate diff`)
- [ ] Knows API/worker do **not** auto-migrate on startup
- [ ] Confirms no production secrets are committed or baked into images
