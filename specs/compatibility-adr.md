# Compatibility ADR - Native API Plus Adapter

Status: Approved for Chapter 16 adapter slice
Version: 2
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
2. Add one compatibility adapter in `packages/catalog` that maps
   `ExternalProduct` → `NewProduct` (`name`→`title`, `slug`→`handle`,
   `price`→`price_cents`, `stock`→`inventory_quantity`, `is_visible`→`published`).
3. Prove the boundary with fixture-based adapter tests
   (`fixtures/external-product.json`) and keep native tests free of external keys.
4. Do **not** add a public partner API, GraphQL proxy, or external fields on native
   handlers in this chapter. A thin HTTP entry point may come later; it is not required
   to teach the adapter boundary.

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
ambiguous. Violates PRD AC-3. Makes every future native change carry external baggage.

## Consequences

### Positive

- One create authority: native domain rules stay the source of truth.
- External shape is isolated in the adapter; deleting or versioning it later is localized.
- Reviewable artifacts: PRD (intent) → this ADR (decision) → `plan.md` / `tasks.md`.
- Adapter unit tests can lock mapping without HTTP or DB; when an HTTP entry point is
  added later, API tests should cover that entry point.

### Negative / costs

- One more route (or entry point) and DTO to document and test.
- Deferred mapping follow-ups (blank `name`, invalid `slug`) stay with native create
  rejection after mapping; not expanded in this chapter.
- Integrators must learn two shapes: native for first-party clients, external for the
  compatibility path only.

### Neutral follow-through

- Existing `import_jobs` worker file format stays native-shaped and out of scope.
- External `price` is integer cents (not a dollar string) for the one fixture.
- External shape has no description field; adapter sets `description: None`.

## Compliance With Existing Architecture

| Layer | Change |
|---|---|
| `apps/api` handlers | Unchanged in Chapter 16 |
| `packages/catalog` | `compatibility` adapter + fixture-backed tests |
| `packages/db` | No schema or query change |
| OpenAPI / GraphQL native create | Unchanged |
| Worker / import_jobs | Unchanged |
| `fixtures/external-product.json` | External input for adapter tests |

## Review

- Status: Chapter 16 adapter slice complete
- Reviewer:
- Notes: Next chapter is guard-skills review, not a public API clone.
