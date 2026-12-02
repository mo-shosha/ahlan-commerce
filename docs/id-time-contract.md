# ID / Time Contract

Product and import-job identifiers and timestamps are created in the domain layer,
not by PostgreSQL defaults and not by HTTP handlers.

## Ownership

| Concern | Owner | Location |
|---|---|---|
| ID generation | `catalog::IdGenerator` | `packages/catalog/src/id.rs` |
| Production IDs | `UuidV7Generator` → `Uuid::now_v7()` | wired in `apps/api/src/main.rs`, `apps/worker/src/main.rs` |
| Clock | `catalog::Clock` | `packages/catalog/src/clock.rs` |
| Production clock | `SystemClock` → `Utc::now()` | same mains as above |
| Tests | `FixedIds` / `FixedClock` | `packages/catalog/src/testing.rs` |

## Rules

1. **UUIDv7 for new rows.** `ProductId` and `ImportJobId` come from `IdGenerator` before
   the DAL insert. SQL inserts receive the id as a parameter (see
   `docs/query-contract.md`).
2. **Application clock for timestamps.** `created_at`, `updated_at`, and
   `published_at` (when published) are set from `Clock::now()` in catalog create /
   publication / import-job flows.
3. **Handlers do not invent ids or times.** REST and GraphQL map transport shapes, then
   call catalog. The DAL executes named queries only.
4. **Deterministic tests.** Integration and unit tests inject fixed ids/clocks so
   scenarios assert exact values.

## Where values are assigned

| Event | ID | Timestamps |
|---|---|---|
| Product create | `ids.new_product_id()` inside `ProductCatalog::new_product` | `clock.now()` for `created_at` / `updated_at`; `published_at` when `published` |
| Product publication update | existing product id | `updated_at` + conditional `published_at` from clock |
| Import job enqueue | `ids.new_import_job_id()` | clock for create/update fields |
| Worker claim / complete / fail | existing job id | clock updates on status transitions |

## Evidence

- Domain unit tests in `packages/catalog/src/service.rs` and `packages/catalog/src/id.rs`
- Scenario mapping in `specs/product-scenarios.md` (PRD-PROD-001 id/timestamp checks)
- Query parameter contract in `docs/query-contract.md`
