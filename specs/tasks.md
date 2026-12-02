# Tasks: Compatibility Adapter

**Input**: [plan.md](plan.md), [compatibility-prd.md](compatibility-prd.md),
[compatibility-adr.md](compatibility-adr.md)

## Chapter 16 (done)

- [x] **T001** Add `fixtures/external-product.json` with external fields
  `name`, `slug`, `price`, `stock`, `is_visible`.
  - **Verify**: file committed; documented in README as external input.

- [x] **T002** Implement `adapt_external_product` in
  `packages/catalog/src/compatibility.rs` mapping to native `NewProduct`
  without calling HTTP handlers.
  - **Verify**: `cargo check -p catalog`; adapter returns `NewProduct` only.

- [x] **T003** Adapter tests load `fixtures/external-product.json` and prove
  mapping; native tests in `service.rs` remain free of external keys.
  - **Verify**: `cargo test -p catalog` passes.

## Not yet (later chapters)

- [ ] HTTP compatibility entry point
- [x] Guard-skills review — recorded in `docs/guard-review.md` (Chapter 17)
- [ ] Public API clone / GraphQL proxy (explicitly rejected)
- [x] Chapter 20 handoff packet — `docs/final-handoff.md`
