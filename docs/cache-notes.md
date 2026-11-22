# Redis Cache Notes

## Why Redis (not local memory)

API and worker are separate processes. An in-memory `HashMap` in the API would
not be visible to the worker, and a restart would empty it. Redis is shared
runtime infrastructure both processes can see.

Redis is **not** the source of truth. Product data and publication state live
in PostgreSQL. Cache entries are disposable speed-ups.

## Cache-aside shape (Chapter 13)

```text
request
  -> GET storefront:product-page:{handle}
       hit  -> return cached HTML
       miss / Redis down / bad JSON
         -> load product from PostgreSQL
         -> render HTML
         -> SET with TTL (ignore SET failure)
         -> return HTML
```

On product create / publication update: `DEL` the key (ignore delete failure).

## Failure mode

`cache::Cache` helpers never panic on Redis errors. They log with `cache_key`
and return a miss / `false` so callers continue through PostgreSQL.

## Observing keys locally

```powershell
make redis-health
docker compose exec redis redis-cli KEYS "storefront:product-page:*"
docker compose exec redis redis-cli GET "storefront:product-page:classic-mug"
```
