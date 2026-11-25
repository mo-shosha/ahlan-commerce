# Implementation Plan: Compatibility Adapter

**Branch**: `chapter-15-compatibility-adapter` (suggested) | **Date**: 2026-11-25
**Input**: [compatibility-prd.md](compatibility-prd.md) + [compatibility-adr.md](compatibility-adr.md)
**Status**: Draft — execute only after mentor approves PRD then ADR

## Summary

Add one compatibility path that accepts a single external product payload, maps it to
native `NewProduct` through a dedicated adapter, and creates the product via existing
`ProductCatalog::create_product`. Native REST/GraphQL create contracts stay unchanged.
No schema, worker, or deployment changes in this chapter.

## Technical Context

| Area | Choice |
|---|---|
| Language | Rust (workspace crates already in use) |
| Domain | `packages/catalog` — adapter + mapping errors |
| HTTP | `apps/api` — one new route, DTO, OpenAPI annotation |
| Persistence | Unchanged (`packages/db` product create) |
| Tests | Adapter unit tests (no DB); API integration test(s) with real PostgreSQL |
| Docs | Regenerate OpenAPI via `make docs-api` after the route exists |

## Constitution / Architecture Check

- [x] Handlers stay thin; business rules stay in catalog
- [x] DAL remains the only SQL owner; no new queries required
- [x] Native public create contracts do not accept external field names
- [x] Feature is independently verifiable via unit + API tests
- [x] Out of scope respected: no import_jobs change, no guard-skills, no deploy

## Project Structure (touched areas)

```text
packages/catalog/src/
  ... existing product create ...
  compatibility.rs          # NEW: external types + adapter → NewProduct
  lib.rs                    # export adapter types/errors as needed

apps/api/src/
  constants.rs              # NEW route constant
  dto.rs                    # external request DTO + From/into adapter input
  handlers.rs               # thin compatibility create handler
  openapi.rs / router       # register route + schema
  tests/                    # API test(s) for success, validation, duplicate slug

docs/generated/openapi.json # regenerate after route lands
specs/
  compatibility-prd.md      # approved intent
  compatibility-adr.md      # approved decision
  plan.md                   # this file
  tasks.md                  # ordered executable tasks
```

## Design Notes

### Adapter

- Input: external struct matching PRD field table (`name`, `slug`, `body`, `price`,
  `stock`, `status`).
- Output: `Result<NewProduct, CompatibilityError>` (name may vary).
- Responsibilities:
  - Validate external-only rules (`price` exact two fraction digits; `status` enum).
  - Map fields per PRD.
  - Do **not** call the DB, assign ids, or set timestamps.
- Native rules (blank title after map, handle format, ranges) may be checked either in
  the adapter (fail fast with clear messages) or by reusing domain validation inside
  `create_product`. Prefer: adapter enforces external-format rules; domain continues to
  enforce native rules on the resulting `NewProduct`.

### Entry point

- REST route: `POST /api/compatibility/products` (name locked here for tasks).
- Request body: external JSON object (not wrapped in `{ "product": ... }` unless tests
  show a strong reason; keep the body as the external object itself for clarity).
- Success: `201` + native product response shape (reuse `ProductResponse` /
  `CreateProductResponse` pattern).
- Errors: reuse existing `AppError` mapping — validation → `400` /
  `validation_failed`; duplicate handle → `409` / `duplicate_product_handle`.

### Serde unknown fields

- Ignore unknown fields (ADR). Document in a short code comment on the external DTO.

## Complexity Tracking

| Topic | Resolution |
|---|---|
| Where does adapter live? | `packages/catalog` so worker/API/tests can share later; only API wires it now |
| Bulk import? | Out of scope — single payload only |
| GraphQL compatibility mutation? | Out of scope this chapter |
| Price as string | Required by PRD; parse in adapter with explicit error message |

## Phases

1. **Artifacts** (this chapter): PRD → ADR → plan → tasks (mentor gates).
2. **Implementation** (next chapter / after ADR approval): execute [tasks.md](tasks.md)
   in order; each task has a verification step.

## Risks

| Risk | Mitigation |
|---|---|
| Adapter duplicates native validation messages poorly | Map clear external errors; let domain errors pass through after successful mapping |
| Accidental pollution of native DTOs | AC-4 + task that asserts native OpenAPI/GraphQL inputs unchanged |
| Scope creep into worker import files | Explicit out of scope; tasks must not edit `import_file.rs` |

## Done When (plan level)

- Mentor has approved PRD and ADR.
- [tasks.md](tasks.md) lists ordered, independently verifiable work with expected
  files/outputs and verification steps.
- No implementation started from this plan until those approvals exist.
