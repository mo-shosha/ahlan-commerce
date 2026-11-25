# Compatibility ADR - Native API Plus Adapter

Status: Draft — awaiting mentor approval; depends on approved [compatibility-prd.md](compatibility-prd.md)
Version: 1
Date: 2026-11-25
Owner: Catalog team

## Context

We need to accept one external product payload (partner/migration shape) and create a
catalog product. Ahlan already has a working native create path:

- Domain: `ProductCatalog::create_product` + `NewProduct` validation
- REST: `POST /api/products`
- GraphQL: `productCreate`
- Persistence: `packages/db` product create

The PRD requires that external field names never become part of the native public create
contracts, and that create rules stay in one place.

## Decision

**Native API plus adapter.**

1. Keep native create contracts and domain rules unchanged.
2. Add one compatibility adapter that maps a validated external payload → `NewProduct`.
3. Add one thin compatibility entry point (REST recommended) that:
   - deserializes the external DTO,
   - calls the adapter,
   - calls existing `ProductCatalog::create_product`,
   - returns the native product / native error mapping.
4. Place adapter mapping logic outside HTTP handlers and outside the DAL (prefer
   `packages/catalog` or a small dedicated module next to catalog), so it is unit-testable
   without PostgreSQL.

Native handlers and GraphQL resolvers must not grow external field names. The domain
create function must not accept external-shaped structs.

## Rejected Alternatives

### 1. Public API clone

Build a second public “partner create API” that reimplements validation, ids, timestamps,
and persistence for the external shape.

**Why rejected:** Duplicates create rules. Drift between native and partner paths is
inevitable. Harder to review and test for one learning feature.

### 2. Raw passthrough

Accept external JSON and write fields (or a JSON blob) straight into storage / SQL
without mapping through `NewProduct` and domain validation.

**Why rejected:** Bypasses catalog rules (handle format, ranges, published_at). Breaks the
HTTP → domain → DAL boundary already taught in this project.

### 3. Native handlers that understand external shapes

Extend `CreateProductRequest` / GraphQL `ProductCreateInput` / `NewProduct` so the same
native endpoints accept `name`/`slug`/`price`/`stock`/`status` (or dual shapes).

**Why rejected:** Pollutes the native contract. Clients and OpenAPI/GraphQL docs become
ambiguous. Violates PRD AC-4. Makes every future native change carry external baggage.

## Consequences

### Positive

- One create authority: native domain rules stay the source of truth.
- External shape is isolated in the adapter; deleting or versioning it later is localized.
- Reviewable artifacts: PRD (intent) → this ADR (decision) → `plan.md` / `tasks.md`.
- Adapter unit tests can lock mapping without HTTP or DB; API tests cover the entry point.

### Negative / costs

- One more route (or entry point) and DTO to document and test.
- Mapping edge cases (`price` string format, `status` enum) need explicit tests.
- Integrators must learn two shapes: native for first-party clients, external for the
  compatibility path only.

### Neutral follow-through

- Existing `import_jobs` worker file format stays native-shaped and out of scope.
- Unknown JSON fields: **ignore** on deserialize (serde default / deny unknown = false)
  so minor partner extras do not hard-fail; document in the plan.
- Empty `body` string: store as empty string (do not normalize to `null` in this chapter).

## Compliance With Existing Architecture

| Layer | Change |
|---|---|
| `apps/api` handlers | Thin compatibility handler only; no new create rules |
| `packages/catalog` | Adapter (+ optional types); reuse `create_product` |
| `packages/db` | No schema or query change for this feature |
| OpenAPI / GraphQL native create | Unchanged |
| Worker / import_jobs | Unchanged |

## Review

- Status: Pending mentor approval
- Reviewer:
- Notes: Do not implement until this ADR is approved. Implementation plan lives in
  [plan.md](plan.md); executable work items in [tasks.md](tasks.md).
