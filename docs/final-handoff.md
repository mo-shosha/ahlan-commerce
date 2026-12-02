# Ahlan Commerce — Final Handoff Packet

**Chapter:** 20 — Final Review  
**Repo:** https://github.com/mo-shosha/ahlan-commerce  
**Checklist:** [handoff-checklist.md](handoff-checklist.md)  
**Mentor walkthrough:** [mentor-walkthrough.md](mentor-walkthrough.md)  
**Date:** 2026-11-30

This file is the single entry point for mentor review. Open the linked evidence; do not
hunt through chat history.

## Public surfaces

| Surface | URL / status |
|---|---|
| Public GitHub repo | https://github.com/mo-shosha/ahlan-commerce |
| Public app URL | **Not published yet.** Coolify-oriented stack is documented in [deployment.md](deployment.md); compose at `docker-compose.coolify.yml`. Blocker and local browser path: [e2e-evidence.md](e2e-evidence.md). |
| CI status | https://github.com/mo-shosha/ahlan-commerce/actions/workflows/ci.yml |
| Latest main run (as of handoff draft) | https://github.com/mo-shosha/ahlan-commerce/actions/runs/46261871627 — **failure** on Format only; Clippy, Tests, Frontend, Generated docs, Atlas, Cornucopia succeeded. Local `cargo fmt --all -- --check` now passes (format-only diff pending push). |

## Spec → plan → tasks

| Artifact | Link |
|---|---|
| Product PRD | [specs/product-prd.md](../specs/product-prd.md) |
| Compatibility PRD | [specs/compatibility-prd.md](../specs/compatibility-prd.md) |
| Compatibility ADR | [specs/compatibility-adr.md](../specs/compatibility-adr.md) |
| Plan | [specs/plan.md](../specs/plan.md) |
| Tasks | [specs/tasks.md](../specs/tasks.md) |
| Scenario specs | [specs/product-scenarios.md](../specs/product-scenarios.md) |

## Architecture and contracts

| Topic | Link |
|---|---|
| Architecture notes | [architecture.md](architecture.md) |
| ID / time contract | [id-time-contract.md](id-time-contract.md) |
| Query / DAL notes | [query-contract.md](query-contract.md), [dal.md](dal.md) |
| Cache keys / contract | [cache-keys.md](cache-keys.md), [cache-contract.md](cache-contract.md) |
| Storefront | [storefront-contract.md](storefront-contract.md) |
| Docker / runtime | [docker-contract.md](docker-contract.md) |
| Deployment prep | [deployment-prep.md](deployment-prep.md) |
| Deployment notes | [deployment.md](deployment.md) |
| CI contract | [ci-contract.md](ci-contract.md) |

## Tests

| Kind | Where |
|---|---|
| Unit (domain / ids / compatibility) | `packages/catalog/src/{service,id,compatibility,records}.rs` |
| Integration (API HTTP + GraphQL + storefront) | `apps/api/tests/` |
| Integration (DAL) | `packages/db/tests/products_dal.rs` |
| Integration (worker) | `apps/worker/tests/import_worker.rs` |
| Integration (cache) | `packages/cache/tests/cache_primitives.rs` |
| Admin e2e (Playwright) | `apps/admin/e2e/products.spec.ts` — evidence notes in [e2e-evidence.md](e2e-evidence.md) |
| Run all Rust tests | `make test` (`cargo test --workspace`) |

## Chapter 03A — public errors vs private root cause

| Evidence | Link |
|---|---|
| Implementation | `apps/api/src/app_error.rs`, `apps/api/src/dto.rs` (`ErrorResponse` / `ErrorDetails`) |
| Debug route | `GET /api/debug/internal-failure` (`apps/api/src/handlers.rs`, constant in `apps/api/src/constants.rs`) |
| Automated test | `apps/api/tests/products_api.rs` → `internal_failure_returns_safe_public_error` |
| Root-cause server log | [logs/root-cause-error.log](logs/root-cause-error.log) |
| Related failed-request capture | [logs/failed-request.log](logs/failed-request.log) |

Public envelope shape: `{ "error": { "code", "message", "request_id" } }` plus `x-request-id`.
Internal `cause` is logged only; never returned in the body.

## Chapter 03B — request tracing

| Evidence | Link |
|---|---|
| Field guide | [observability-notes.md](observability-notes.md) |
| Success capture | [logs/success-request.log](logs/success-request.log) |
| Failed capture | [logs/failed-request.log](logs/failed-request.log) |
| Middleware / spans | `apps/api/src/middleware.rs`, `TraceLayer` in `apps/api/src/lib.rs` |

Logged request fields include `request_id`, `method`, `route`, `status`, `latency_ms`,
and `error_code` when applicable.

## Docs (generated vs written)

| Kind | Link |
|---|---|
| Generated OpenAPI | [generated/openapi.json](generated/openapi.json) |
| Generated GraphQL SDL | [generated/schema.graphql](generated/schema.graphql) |
| Doc index / Scalar | [api.md](api.md) (`/docs/scalar` when API is up) |
| Setup | [setup.md](setup.md) |
| Commands / ops | [commands.md](commands.md), [operations.md](operations.md) |
| GraphQL examples | [graphql.md](graphql.md) |

Regenerate / check: `make docs-api` / `make docs-api-check`.

## Compatibility adapter

| Evidence | Link |
|---|---|
| ADR | [specs/compatibility-adr.md](../specs/compatibility-adr.md) |
| Fixture | [fixtures/external-product.json](../fixtures/external-product.json) |
| Adapter | `packages/catalog/src/compatibility.rs` |
| Guard dispositions | [guard-review.md](guard-review.md) |

## Guard skills

Chapter 17 review of the compatibility slice: [guard-review.md](guard-review.md)

- Clean Code: 2 nits rejected  
- Test Guard: TG-01 accepted (test consolidation); TG-02 resolved via TG-01  
- Docs Guard: DG-01…DG-05 accepted and fixed in docs  

## Open gaps (honest)

1. **Public app URL** — not live; use local path in [e2e-evidence.md](e2e-evidence.md) until Coolify publishes hosts.
2. **CI green on `main`** — Format was the only failing job on the latest run; rustfmt fixes are in the working tree and must be pushed for Actions to go green.
3. **Playwright not in CI** — e2e is documented and runnable locally; not a required Actions job yet.

## Completion path (mentor narrative)

```text
idea → PRD → ADR → plan.md → tasks.md → implementation
  → tests → docs → guards → CI → Coolify → handoff
```

Explain each step from [mentor-walkthrough.md](mentor-walkthrough.md) without reading code line by line.
