# CI Contract

GitHub Actions must prove the repository is deployable before Coolify (or any host)
builds from `main`. Workflow file: [`.github/workflows/ci.yml`](../.github/workflows/ci.yml).

Status page: https://github.com/mo-shosha/ahlan-commerce/actions/workflows/ci.yml

## Required checks

| Job | What it proves | Command |
|---|---|---|
| Format | Rust sources match `rustfmt` | `cargo fmt --all -- --check` |
| Clippy | No Clippy failures across workspace targets | `cargo clippy --workspace --all-targets` |
| Tests | Unit + integration tests (Postgres + Redis services) | `cargo test --workspace` |
| Frontend build | Admin typecheck/production Vite build | `npm ci` + `npm run build` in `apps/admin` |
| Generated API docs | OpenAPI + GraphQL SDL match code | `make docs-api-check` |
| Atlas migrations | Migration SQL applies cleanly | `atlas migrate apply --env local` |
| Cornucopia regeneration | `packages/db/generated` is not stale | `make cornucopia-generate` then `git diff --exit-code` |

Make aliases for local runs are listed in `docs/commands.md`.

## Explicitly out of CI (today)

- Playwright admin e2e (`make test-admin-e2e`) — run locally; see `docs/e2e-evidence.md`
- Coolify image build / live deploy — covered by `docs/docker-contract.md` and
  `docs/deployment.md`, not by this workflow
- Refinery deploy migrate (`make db-migrate-deploy`) — deploy-time, not planning CI

## Deploy gate meaning

A green CI run means: format, lint, tests with real Postgres/Redis, admin build,
generated docs, Atlas apply, and Cornucopia bindings are consistent with the commit.
It does **not** by itself prove a public Coolify URL is healthy — that needs the
hosted health checks in `docs/deployment.md`.
