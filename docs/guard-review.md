# Chapter 17 — Guard Skills Review

**Date**: 2026-11-26  
**Scope**: Chapter 16 compatibility adapter (`ExternalProduct` → `NewProduct`)  
**Guards run**: clean-code-guard, test-guard, docs-guard  

Primary implementation under review:

- `packages/catalog/src/compatibility.rs`
- `packages/catalog/src/lib.rs`
- `fixtures/external-product.json`

Approved requirements / architecture context:

- `specs/compatibility-prd.md`
- `specs/compatibility-adr.md`
- `specs/plan.md`
- `specs/tasks.md`

---

## Review summary

- All three guards were run against the Chapter 16 adapter slice.
- **Clean Code:** 0 critical, 0 important, 2 nits (both rejected).
- **Test Guard:** 0 must-fix, 1 should-fix, 1 worth-noting (TG-01 fixed; TG-02 resolved via TG-01).
- **Docs Guard:** 2 must-fix, 1 should-fix, 2 worth-noting (all five accepted and fixed in docs only).
- TG-01 was fixed in `packages/catalog/src/compatibility.rs` (test consolidation only; production adapter unchanged).
- Documentation fixes were made only in `specs/compatibility-adr.md`, `README.md`, and `docs/learning-log.md`.
- `cargo test -p catalog` passed with **17** tests and **0** failures after the changes.
- No HTTP/GraphQL compatibility endpoint was added.
- No deployment was performed.
- No mentor-review items remain.

Remaining Chapter 16 test coverage is **adequate for the approved one-fixture scope**. Deferred edge cases from the PRD were not expanded.

---

## Clean Code Guard

### Finding: CC-01 — Extra blank lines between types

**Severity:** Nit  

**Location:** `packages/catalog/src/compatibility.rs` (between `ExternalProduct` and `adapt_external_product`)  

**Evidence:** Two blank lines separated the struct and the adapter function; neighboring catalog modules typically use a single blank line between items.  

**Decision:** rejected  

**Reason:** Optional formatting nit. No correctness, contract, or maintainability issue worth changing for Chapter 17.  

**Follow-up:** None.

---

### Finding: CC-02 — External Rust field `price` holds cents

**Severity:** Nit  

**Location:** `packages/catalog/src/compatibility.rs` — `ExternalProduct.price` and mapping into `NewProduct.price_cents`  

**Evidence:** External JSON/Rust field is named `price` while the native field is `price_cents`. The PRD and fixture define external `price` as integer cents; the adapter maps `price_cents: external.price`.  

**Decision:** rejected  

**Reason:** The external JSON contract intentionally uses `price`. Renaming the JSON key would violate the approved PRD/fixture. The current mapping is explicit and correct.  

**Follow-up:** None. Do not rename the external JSON key.

---

## Test Guard

### Finding: TG-01 — Second test did not exercise the adapter

**Severity:** Should fix (Rule 4)  

**Location:** `packages/catalog/src/compatibility.rs` — former `fixture_uses_external_field_names`  

**Evidence:** That test loaded the fixture and asserted external DTO field values but never called `adapt_external_product`. It would still pass if the adapter were removed, and it duplicated golden literals already covered by the mapping test.  

**Decision:** accepted  

**Reason:** Unjustified duplicate scenario under test-guard Rule 4; consolidation strengthens one meaningful fixture→mapping test.  

**Follow-up:** Fixed. Consolidated external JSON key assertions and native mapping assertions (including `description: None`) into `fixture_maps_to_native_new_product`, still loading via `load_external_product_fixture()`. Removed `fixture_uses_external_field_names`.

---

### Finding: TG-02 — Duplicate golden values across fixture and tests

**Severity:** Worth noting  

**Location:** `packages/catalog/src/compatibility.rs` test literals vs `fixtures/external-product.json`  

**Evidence:** Values such as `"Coffee Mug"`, `"coffee-mug"`, `2500`, and `12` appeared in the fixture and in both pre-consolidation tests.  

**Decision:** accepted (resolved through TG-01)  

**Reason:** Mapping-test expected values are appropriate; the extra duplication lived mainly in the redundant second test.  

**Follow-up:** No separate code change. Resolved by the TG-01 consolidation.

---

### Test coverage conclusion

After TG-01, adapter coverage for the approved Chapter 16 scope is adequate:

- Canonical fixture load from `fixtures/external-product.json` (AC-5).
- External JSON keys `name`, `slug`, `price`, `stock`, `is_visible` asserted.
- Full native mapping asserted, including `description: None` (AC-1).
- No HTTP/GraphQL/DAL coupling in the unit test (AC-2 by construction).
- Deferred PRD edge cases (blank `name`, invalid `slug` expansion, unknown fields, second fixture variants) were **not** added.

No additional test-guard findings were recorded.

---

## Docs Guard

### Finding: DG-01 — ADR implied API tests already cover an entry point

**Severity:** Must fix (Rule 3)  

**Location:** `specs/compatibility-adr.md` (Positive consequences)  

**Evidence:** Prior wording said API tests cover the entry point. Chapter 16 left `apps/api` unchanged; HTTP compatibility entry point remains future work in `specs/tasks.md`.  

**Decision:** accepted  

**Reason:** Present-tense coverage claim did not match the shipped slice.  

**Follow-up:** Fixed. Wording now states that when an HTTP entry point is added later, API tests should cover that entry point. Does not imply the entry point currently exists.

---

### Finding: DG-02 — Wrong PRD acceptance-criterion citation

**Severity:** Must fix (Rule 3)  

**Location:** `specs/compatibility-adr.md` (rejected alternative: native handlers that understand external shapes)  

**Evidence:** Text cited “Violates PRD AC-4.” AC-4 is native *tests* stay native; polluting native create contracts is AC-3.  

**Decision:** accepted  

**Reason:** Incorrect AC reference misdirects reviewers.  

**Follow-up:** Fixed. Citation changed from `AC-4` to `AC-3`.

---

### Finding: DG-03 — ADR listed nonexistent mapping edge cases

**Severity:** Should fix (Rule 3)  

**Location:** `specs/compatibility-adr.md` (Negative / costs)  

**Evidence:** Prior wording mentioned `price` string-format and `status` enum edge cases. The approved contract uses integer `price` (cents) and boolean `is_visible`; `ExternalProduct` has no `status`.  

**Decision:** accepted  

**Reason:** Contradicted the approved PRD/ADR payload and the ADR’s own integer-cents note.  

**Follow-up:** Fixed. Replacement wording records deferred blank `name` / invalid `slug` as native create rejection after mapping, not expanded in this chapter. Verified against native validation in `packages/catalog/src/service.rs` (`title.trim().is_empty()` → `ValidationFailed`; `is_url_safe_handle` → `InvalidHandle`).

---

### Finding: DG-04 — README omitted description mapping

**Severity:** Worth noting  

**Location:** `README.md` (compatibility mapping line)  

**Evidence:** README listed the five external→native field mappings but omitted that the external payload has no `description` and native `description` is `None` (`compatibility.rs`).  

**Decision:** accepted  

**Reason:** Incomplete relative to PRD/ADR and implementation.  

**Follow-up:** Fixed. README mapping line now states the external payload has no `description` and native `description` is `None`.

---

### Finding: DG-05 — Learning log undersold the consolidated adapter test

**Severity:** Worth noting  

**Location:** `docs/learning-log.md` (Chapter 16 notes)  

**Evidence:** Prior text said adapter tests “prove mapping only.” After TG-01, the consolidated test also asserts external JSON keys.  

**Decision:** accepted  

**Reason:** Description drifted from the post–TG-01 test behavior.  

**Follow-up:** Fixed. Learning log now says the consolidated fixture test checks external JSON keys and proves native field mapping.

---

## Changes made during Chapter 17

| Area | Files | Nature |
|---|---|---|
| Tests | `packages/catalog/src/compatibility.rs` | TG-01 consolidation only (no production logic change) |
| Docs | `specs/compatibility-adr.md`, `README.md`, `docs/learning-log.md` | DG-01…DG-05 wording fixes |
| Record | `docs/guard-review.md` | This file |

**Not changed in Chapter 17 follow-ups:** fixture, PRD, plan, tasks, native REST/GraphQL create surfaces, DAL, deployment config.

## Verification

```text
cargo test -p catalog
→ test result: ok. 17 passed; 0 failed
```
