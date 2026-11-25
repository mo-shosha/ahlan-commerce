# Compatibility PRD - External Product Payload Adapter

Status: Draft — awaiting mentor approval before ADR / planning
Version: 1
Owner: Catalog team
Related: [product-prd.md](product-prd.md), [compatibility-adr.md](compatibility-adr.md)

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

One object (not a list). Required unless marked optional:

| External field | Type | Maps to native | Rule |
|---|---|---|---|
| `name` | string | `title` | Must contain at least one non-space character. |
| `slug` | string | `handle` | Same handle rules as [product-prd.md](product-prd.md): lowercase `a-z`, `0-9`, single hyphens; not start/end with `-`; unique. |
| `body` | string or null | `description` | Optional. Missing or `null` → native `description: null`. |
| `price` | string | `price_cents` | Decimal dollars with exactly two fraction digits, e.g. `"19.99"`. Converted as cents = dollars × 100. Must fit native `price_cents` range (`0` … `2147483647`). |
| `stock` | integer | `inventory_quantity` | Whole number from `0` to `2147483647`. |
| `status` | string | `published` | `"active"` → `published: true`. `"draft"` → `published: false`. Any other value is invalid. |

Example valid payload:

```json
{
  "name": "Coffee Mug",
  "slug": "coffee-mug",
  "body": "Ceramic mug for daily coffee.",
  "price": "25.00",
  "stock": 12,
  "status": "active"
}
```

After a successful import, the catalog product must match what a direct native create
would have produced for the mapped fields (plus system fields `id`, timestamps,
`published_at`).

## Acceptance Criteria

### AC-1 Successful adapt and create (PRD-COMPAT-001)

- Given a valid external product payload and no existing product with that `slug`,
  when the compatibility entry point is invoked,
  then the API answers with the same success outcome as native create (`201` for REST,
  or the created product for an equivalent call),
  and the saved product has native fields mapped as in the table above,
  and listing products afterwards includes that product.

### AC-2 Invalid external payload rejected before create (PRD-COMPAT-002)

- Given a payload that fails the external contract (blank `name`, bad `slug`,
  malformed `price`, negative/`stock` out of range, unknown `status`, broken JSON,
  or missing required fields),
  when the compatibility entry point is invoked,
  then the caller gets a client error (`400` for REST) with a clear message,
  and no product is saved.

### AC-3 Native create rules still apply after mapping (PRD-COMPAT-003)

- Given a valid external payload whose `slug` already exists as a product handle,
  when the compatibility entry point is invoked,
  then the caller gets the same duplicate-handle conflict as native create
  (`409`, code `duplicate_product_handle`),
  and the existing product is unchanged.

### AC-4 Adapter does not change native public create contracts (PRD-COMPAT-004)

- Given the existing native REST and GraphQL create surfaces,
  when this feature ships,
  then `POST /api/products` and `productCreate` still accept only the native shape,
  and they do not grow external field names (`name`, `slug`, `price`, `stock`, `status`).

### AC-5 Mapping is explicit and testable in isolation (PRD-COMPAT-005)

- Given a fixed external payload,
  when the adapter runs alone (no HTTP, no database),
  then it returns the exact `NewProduct` expected by the mapping table,
  or a mapping/validation error that does not persist anything.

## Out Of Scope

- Bulk external file import or changing the existing `import_jobs` / worker native JSON
  contract (`fixtures/products-import.json` shape).
- Cloning a second public “partner API” that reimplements create rules.
- Raw passthrough of external JSON into persistence or SQL.
- Teaching native handlers or `ProductCatalog::create_product` to read external fields.
- Update, delete, or publish-only flows via the adapter.
- Authentication, permissions, rate limits, or multi-tenant partner keys.
- Deployment, guard-skills, or implementation before mentor approval of this PRD and
  the following ADR.
- Supporting more than one external schema version in this chapter.

## Edge Cases

1. **`price` with wrong fraction digits** — `"25"`, `"25.0"`, `"25.000"` are rejected;
   only exactly two digits after the decimal point are accepted.
2. **`price` with non-numeric text** — `"abc"`, `""`, `"$25.00"` are rejected.
3. **`price` that overflows cents** — value that would exceed `2147483647` cents is
   rejected before create.
4. **Fractional cents attempt** — not representable under the two-digit rule; rejected
   by the `price` format check.
5. **`status` case sensitivity** — only exact `"active"` and `"draft"`; `"Active"` /
   `"ACTIVE"` are invalid.
6. **Extra unknown fields** — ignore on deserialize (forward compatible) or reject;
   decide in ADR and keep one behavior covered by a test.
7. **Empty `body` string** — allowed; stored as empty description string (distinct from
   missing/`null` → `null`), unless mentor prefers normalizing `""` to `null`.
8. **Whitespace-only `name`** — rejected the same way as blank native `title`.
9. **Concurrent create on same `slug`** — database unique handle still wins; same
   conflict outcome as native create (no new race-handling requirement).

## Open Questions

1. Should the compatibility entry point be a new REST route (recommended for
   reviewability) or a library-only adapter first used only from tests/scripts?
   → ADR proposes `POST /api/compatibility/products`; confirm at ADR review.
2. Should unknown JSON fields be ignored or rejected?
   → ADR proposes ignore; confirm at ADR review.
3. Should `body: ""` normalize to `null`?
   → ADR proposes keep empty string; confirm at ADR review.

## Review

- Status: Pending mentor approval
- Reviewer:
- Notes: Do not start ADR technical lock-in until this PRD is approved.
