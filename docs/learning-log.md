## What I Expect to Learn from Ahlan Commerce 

- learn how to build a complete software project step by step using Rust and modern software engineering practices.

- Through Ahlan Commerce, I want to:

- Improve my Rust programming skills through practical implementation.
- Learn how to build REST APIs using Axum.
- Understand database design and PostgreSQL integration.
- Learn how to write clean, maintainable, and testable code.
- Understand error handling, logging, and observability.
- Learn how to document technical decisions and project requirements.
- Gain experience with frontend development and API integration.
- Understand background workers, caching, and deployment.
- Improve my debugging and code review skills.

## Chapter 11 notes (background worker)

What changed in my mental model:

- `POST /api/import-jobs` returning `202` only means "job accepted / queued", not "products imported".
- Durable job rows (`import_jobs`) are what make crash recovery possible. A spawned Tokio task
  inside the HTTP handler would disappear if the API process died.
- The worker owns file validation and product creation. The API only checks the request shape
  (`input_path` present and non-empty).
- Retries are explicit state: `failed -> queued` keeps `attempts`. After 3 attempts the worker
  stops claiming the job even if someone requeues it.
- Logs need `job_id` + `attempt` + `status` (and a safe reason on failure), not the whole file.

## Chapter 12 notes (Redis cache)

What changed in my mental model:

- Redis is shared across API and worker processes. A local `HashMap` would hide that boundary.
- Redis is not the source of truth. PostgreSQL and domain rules stay authoritative when the
  cache is empty, stale, or down.
- Cache-aside means: try shared cache first, fall back to DB/render, then try to fill the cache.
  SET/DEL failures must not fail the user-facing write or read.
- Key format is intentional: `storefront:product-page:{handle}` names surface, artifact, and
  route param. Constants live in `cache::keys`; handlers must not inline the string.
- Required logs are `cache hit`, `cache miss`, `cache set failure`, `cache delete failure`,
  and `Redis unavailable fallback`, always with `cache_key` and never with secrets.
- Chapter 12 only adds runtime + primitives. Storefront HTML cache-aside lands in Chapter 13.

## Chapter 13 notes (storefront rendering)

What changed in my mental model:

- Storefront is a read path with user-visible correctness, not just string building.
- Three boundaries stay separate: context (what data), renderer (HTML), cache (freshness).
- Cache-aside: GET Redis → miss/error → PostgreSQL + render → SET with TTL (ignore SET fail).
- Create and publication update must `DEL storefront:product-page:{handle}` so stale HTML
  is never served after a write; TTL is only a safety net.
- Redis down still returns correct HTML from PostgreSQL; unpublished/missing stays 404.

## Chapter 14 notes (generated + written docs)

What changed in my mental model:

- Generated docs answer “what does the API expose now?” Written docs answer “why is it
  shaped this way, and how do I run it?”
- utoipa annotations + `export_docs` make OpenAPI reproducible; GraphQL SDL is a separate
  artifact from the same binary.
- `make docs-api-check` in CI is what keeps generated files honest — without it, docs drift.

## Chapter 15 notes (Spec Kit workflow)

What changed in my mental model:

- Spec Kit turns vague “AI write the feature” into reviewable stages:
  discussion → PRD → ADR → plan.md → tasks.md → implementation.
- Mentor gates matter: PRD before ADR, ADR before code. Tasks must be independently
  verifiable so an agent (or human) can execute without re-inventing scope.

## Chapter 16 notes (compatibility adapter)

What changed in my mental model:

- Compatibility is a boundary: external shape → adapter → native command → native
  behavior. The adapter must not redefine the native product model.
- Native tests prove native behavior without external keys. The consolidated adapter
  fixture test loads `fixtures/external-product.json`, checks external JSON keys, and
  proves native field mapping.
- A public API clone of another platform is the wrong shortcut; keep native contracts
  platform-owned.

## Chapter 20 notes (final handoff)

What changed in my mental model:

- Handoff is an evidence index, not a second architecture essay. Mentors need one file
  (`docs/final-handoff.md`) that links PRD → ADR → plan → tasks → tests → docs →
  guards → CI → deploy contracts.
- Honesty about gaps (no public Coolify URL yet; CI Format red until rustfmt push) is
  part of readiness, not a failure of the packet.
- Explaining the system for mentors means narrating ownership and contracts, not
  reading handlers line by line (`docs/mentor-walkthrough.md`).
