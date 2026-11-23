# Chapter 12 Cache Keys

Use named constants for cache keys. Do not inline these strings in handlers.

## `storefront:product-page:{handle}`

Built by `cache::keys::storefront_product_page(handle)`.

| Segment | Meaning |
|---|---|
| `storefront` | The read surface |
| `product-page` | The cached artifact |
| `{handle}` | Product handle from the storefront route |

Chapter 13 connects this key to the storefront render path (value shape, TTL, cache-aside).
