# Tasks: Compatibility Adapter

**Input**: [plan.md](plan.md), [compatibility-prd.md](compatibility-prd.md),
[compatibility-adr.md](compatibility-adr.md)
**Status**: Draft — start only after mentor approves PRD then ADR
**Rule**: Complete tasks in order. Each task is independently verifiable. Do not bundle
implementation across unchecked tasks.

## Phase 1 — Adapter (no HTTP)

- [ ] **T001** Define external product input type and mapping error type in
  `packages/catalog/src/compatibility.rs`, and export what the API will need from
  `packages/catalog/src/lib.rs`.
  - **Expected output**: `compatibility.rs` compiles; module wired in `lib.rs`.
  - **Verify**: `cargo check -p catalog` succeeds.

- [ ] **T002** Implement `adapt_external_product(...) -> Result<NewProduct, ...>` with
  PRD field mapping (`name`→`title`, `slug`→`handle`, `body`→`description`,
  `price`→`price_cents`, `stock`→`inventory_quantity`, `status`→`published`) and
  external-format checks (exact two-decimal `price`, `status` in `active`|`draft`).
  - **Expected output**: Pure mapping function; no DB, ids, or timestamps.
  - **Verify**: `cargo check -p catalog` succeeds; function is callable from unit tests.

- [ ] **T003** Add unit tests in `packages/catalog/src/compatibility.rs` (or a colocated
  test module) for: happy-path mapping, blank name, invalid slug format deferred or
  surfaced, malformed price, unknown status, optional/missing `body` → `null`,
  `status: "draft"` → `published: false`.
  - **Expected output**: Unit tests covering PRD-COMPAT-005 and core PRD-COMPAT-002
    mapping cases.
  - **Verify**: `cargo test -p catalog compatibility` (or the chosen test filter) passes
    without PostgreSQL.

## Phase 2 — HTTP entry point

- [ ] **T004** Add route constant for `POST /api/compatibility/products` in
  `apps/api/src/constants.rs`.
  - **Expected output**: Named constant used by router/handler (no hard-coded path
    strings in the handler).
  - **Verify**: `cargo check -p api` succeeds after constant is referenced or at least
    defined; grep shows a single source of truth for the path.

- [ ] **T005** Add external request DTO in `apps/api/src/dto.rs` matching the PRD
  external fields; ignore unknown fields; convert into catalog adapter input.
  - **Expected output**: Deserialize-only DTO; native `CreateProductRequest` unchanged.
  - **Verify**: `cargo check -p api` succeeds; native create DTO fields still
    `title`/`handle`/`price_cents`/… only.

- [ ] **T006** Implement thin handler: parse JSON → adapter →
  `ProductCatalog::create_product` → `201` + native product response; map catalog errors
  through existing `AppError` (validation `400`, duplicate handle `409`).
  - **Expected output**: Handler (+ router registration + OpenAPI annotation) with no
    create-rule logic beyond calling adapter + catalog.
  - **Verify**: `cargo check -p api` succeeds; handler source does not reference SQL.

- [ ] **T007** Regenerate API docs so the new route appears in the generated OpenAPI
  artifact.
  - **Expected output**: Updated `docs/generated/openapi.json` (and any schema sync
    `make docs-api` already performs).
  - **Verify**: `make docs-api` then `make docs-api-check` pass; OpenAPI lists
    `/api/compatibility/products`.

## Phase 3 — Verification against PRD

- [ ] **T008** API test: valid external payload creates a product (PRD-COMPAT-001).
  - **Expected output**: Test in `apps/api/tests/` (new file or existing products API
    test module) posting to the compatibility route; asserts `201` and mapped fields;
    product appears on list.
  - **Verify**: `cargo test -p api` (with `DATABASE_URL` + DB up) runs the new test
    green.

- [ ] **T009** API test: invalid external payload returns `400` and saves nothing
  (PRD-COMPAT-002). Cover at least one of: bad `price`, unknown `status`, blank `name`.
  - **Expected output**: Automated test; catalog count unchanged.
  - **Verify**: Targeted `cargo test -p api <test_name>` passes.

- [ ] **T010** API test: duplicate `slug` returns `409` /
  `duplicate_product_handle` (PRD-COMPAT-003).
  - **Expected output**: Create native or compatibility product first; second
    compatibility create with same slug conflicts; first row unchanged.
  - **Verify**: Targeted `cargo test -p api <test_name>` passes.

- [ ] **T011** Confirm native create contracts unchanged (PRD-COMPAT-004).
  - **Expected output**: Short checklist note in the PR or a test/assert that
    `CreateProductRequest` / GraphQL `ProductCreateInput` still lack external field
    names; OpenAPI native `POST /api/products` body unchanged aside from unrelated
    churn.
  - **Verify**: Inspect `apps/api/src/dto.rs` + generated OpenAPI; native create request
    properties remain `title`, `handle`, `description`, `price_cents`,
    `inventory_quantity`, `published` only.

## Phase 4 — Closeout

- [ ] **T012** Add a brief Chapter 15 note to `docs/learning-log.md` describing the
  Spec Kit workflow used (PRD → ADR → plan → tasks) and the native-API-plus-adapter
  decision in one short paragraph.
  - **Expected output**: Learning-log section only; no implementation changes.
  - **Verify**: File renders as Markdown; mentions mentor gates and adapter boundary.

## Explicitly Not Tasks (yet)

- Changing `apps/worker` or `fixtures/products-import.json`
- Schema / Atlas migrations
- GraphQL compatibility mutation
- Guard-skills / deployment
- Implementation before PRD and ADR mentor approval

## Coverage Map

| PRD criteria | Tasks |
|---|---|
| PRD-COMPAT-001 | T006, T008 |
| PRD-COMPAT-002 | T002, T003, T009 |
| PRD-COMPAT-003 | T006, T010 |
| PRD-COMPAT-004 | T005, T011 |
| PRD-COMPAT-005 | T001–T003 |
