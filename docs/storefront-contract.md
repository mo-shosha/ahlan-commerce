# Chapter 13 Storefront Contract

## `GET /products/{handle}`

| Status | Meaning |
|---|---|
| `200` | HTML page for a **published** product |
| `404` | Product not found **or** not published |

### Minimum HTML content (200)

- product title
- product price
- inventory availability message

Do not use Liquid, mayya, or private theme engine code in Ahlan.

## Ownership split

| Concern | Code |
|---|---|
| What data the page needs | `apps/api/src/storefront/context.rs` |
| How data becomes HTML | `apps/api/src/storefront/render.rs` |
| Freshness (get / set / invalidate) | `apps/api/src/storefront/page.rs` + `packages/cache` |

## Cache

See `docs/cache-contract.md`. Key: `storefront:product-page:{handle}`.
