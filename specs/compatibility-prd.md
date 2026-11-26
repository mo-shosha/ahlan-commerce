# Compatibility PRD - External Product Payload Adapter

Status: Approved for Chapter 16 adapter slice (fixture + mapping + boundary tests)
Version: 2
Owner: Catalog team
Related: [product-prd.md](product-prd.md), [compatibility-adr.md](compatibility-adr.md),
[plan.md](plan.md), [tasks.md](tasks.md)

## Problem

Partners and migration tools send product data in an external JSON shape that does not
match Ahlan's native create contract (`title`, `handle`, `price_cents`, …). Today the
only create paths understand the native shape. We need one compatibility adapter that
turns a single external product payload into native create input, then reuses existing
create behavior, without teaching HTTP handlers or the domain about the external shape.

## Discussion (source)

> Add one compatibility adapter for importing an external product payload into native
> product create behavior.

## Users

- **Integrator / migration script**: posts or feeds one external product object into
  Ahlan's compatibility entry point.
- **Store owner / admin**: ends up with a normal catalog product after a successful
  import; they do not need to know the external field names.
- **API / catalog engineer**: keeps one native create contract; only the adapter knows
  the external mapping.

## User Story

As an integrator, I want to submit one external product payload and have Ahlan create a
native product through the existing create rules, so that partner or migration data
lands in the catalog without cloning or bypassing the native API.

## Terms

| Term | Meaning |
|---|---|
| Native create | Existing product create behavior: validate `NewProduct`, assign id/timestamps, persist, return the saved product (REST `POST /api/products`, GraphQL `productCreate`, and catalog `create_product`). |
| External product payload | One JSON object in the partner/migration shape defined below. Not the bulk native import file used by `POST /api/import-jobs`. |
| Compatibility adapter | Pure mapping from a valid external payload to native `NewProduct`. It does not persist, assign ids, or invent create rules. |
| Compatibility entry point | The thin transport that accepts the external payload, calls the adapter, then calls native create. Handlers stay free of external field names beyond deserializing into an external DTO. |

## External Payload Contract

One object (not a list). Canonical fixture: `fixtures/external-product.json`.

| External field | Type | Maps to native | Rule |
|---|---|---|---|
| `name` | string | `title` | Partner display name. Native blank-title rules apply when create runs. |
| `slug` | string | `handle` | Partner URL key. Native handle rules apply when create runs. |
| `price` | integer | `price_cents` | Already in cents (not a dollar string). |
| `stock` | integer | `inventory_quantity` | On-hand quantity. |
| `is_visible` | boolean | `published` | `true` → published; `false` → draft. |

`description` is not present on the external shape; the adapter sets native
`description` to `null`.

Example (same as the committed fixture):

```json
{
  "name": "Coffee Mug",
  "slug": "coffee-mug",
  "price": 2500,
  "stock": 12,
  "is_visible": true
}
```

After mapping, callers may pass the `NewProduct` into native create. Native create
still owns validation, ids, timestamps, and persistence.

## Acceptance Criteria

### AC-1 Fixture maps to native command (PRD-COMPAT-001)

- Given `fixtures/external-product.json`,
  when the adapter runs,
  then it returns `NewProduct` with `title`/`handle`/`price_cents`/
  `inventory_quantity`/`published` mapped as in the table, and `description: null`.

### AC-2 Adapter stays off the HTTP/native-handler path (PRD-COMPAT-002)

- Given the adapter function,
  when it maps an external payload,
  then it does not call HTTP handlers, GraphQL resolvers, or the DAL.

### AC-3 Native create contracts stay native (PRD-COMPAT-003)

- Given the existing native REST and GraphQL create surfaces,
  when this chapter ships,
  then they still accept only the native shape and do not grow external field names
  (`name`, `slug`, `price`, `stock`, `is_visible`).

### AC-4 Native tests stay native (PRD-COMPAT-004)

- Given native product create/list tests,
  when they run,
  then they do not load or mention the external fixture keys.

### AC-5 Adapter tests use the external fixture (PRD-COMPAT-005)

- Given adapter tests,
  when they run,
  then they load `fixtures/external-product.json` and prove the mapping.

## Out Of Scope

- Public API clone of another platform / partner-shaped REST or GraphQL surface.
- Passthrough GraphQL proxy.
- Compatibility behavior inside native handlers.
- Bulk external import or changing `import_jobs` / `fixtures/products-import.json`.
- Broad adapter coverage beyond the one committed product fixture.
- Guard-skills review and deployment changes.

## Edge Cases (deferred beyond one fixture)

1. Blank `name` / invalid `slug` — native create rejects after mapping; not expanded here.
2. Unknown JSON fields — not required for the single fixture; keep adapter focused.
3. Missing `description` on external shape — always maps to native `null`.

## Review

- Status: Chapter 16 slice implemented (adapter + fixture tests)
- Reviewer:
- Notes: HTTP compatibility entry point remains future work; not part of Chapter 16.
