# Chapter 20 — Handoff Checklist

Use this list to verify the packet in `docs/final-handoff.md`. Status values:

- **present** — linked evidence exists in the repo
- **partial** — local/repo evidence exists; public or green-gate item still open
- **missing** — required evidence not available yet

| # | Required evidence | Status | Pointer |
|---|---|---|---|
| 1 | Public GitHub repo | present | https://github.com/mo-shosha/ahlan-commerce |
| 2 | Public app URL | missing | Coolify notes ready; no public hostname yet — `docs/e2e-evidence.md`, `docs/deployment.md` |
| 3 | CI status | partial | Workflow present; latest main run failed Format (fixed locally, awaiting push) — https://github.com/mo-shosha/ahlan-commerce/actions/workflows/ci.yml |
| 4 | PRD | present | `specs/product-prd.md`, `specs/compatibility-prd.md` |
| 5 | ADR | present | `specs/compatibility-adr.md` |
| 6 | plan.md | present | `specs/plan.md` |
| 7 | tasks.md | present | `specs/tasks.md` |
| 8 | Scenario specs | present | `specs/product-scenarios.md` |
| 9 | Unit tests | present | e.g. `packages/catalog/src/service.rs`, `id.rs`, `compatibility.rs` |
| 10 | Integration tests | present | `apps/api/tests/*`, `packages/db/tests/*`, `apps/worker/tests/*`, `packages/cache/tests/*` |
| 11 | End-to-end test evidence | partial | Spec + local command in `docs/e2e-evidence.md`; hosted e2e blocked |
| 12 | Manual browser evidence (only if automation blocked) | present (blocker-linked) | `docs/e2e-evidence.md` |
| 13 | Generated API docs | present | `docs/generated/openapi.json`, `docs/generated/schema.graphql`, index `docs/api.md` |
| 14 | Written setup docs | present | `docs/setup.md` |
| 15 | Chapter 03A error handling + tests + root-cause log | present | `apps/api/src/app_error.rs`, `apps/api/tests/products_api.rs`, `docs/logs/root-cause-error.log` |
| 16 | Chapter 03B tracing + success/failed logs | present | `docs/observability-notes.md`, `docs/logs/success-request.log`, `docs/logs/failed-request.log` |
| 17 | ID/time contract | present | `docs/id-time-contract.md` |
| 18 | Architecture notes | present | `docs/architecture.md` |
| 19 | Compatibility adapter ADR + fixture tests | present | `specs/compatibility-adr.md`, `fixtures/external-product.json`, catalog compatibility tests |
| 20 | Deployment preparation notes | present | `docs/deployment-prep.md` |
| 21 | Docker/runtime contract | present | `docs/docker-contract.md` |
| 22 | Deployment notes | present | `docs/deployment.md` |
| 23 | CI contract + CI status link | present / partial | `docs/ci-contract.md` + Actions link above |
| 24 | Guard-skills findings and dispositions | present | `docs/guard-review.md` |
| 25 | Final handoff summary | present | `docs/final-handoff.md` |
| 26 | Mentor explanation walkthrough | present | `docs/mentor-walkthrough.md` |
