# End-To-End Test Evidence

## Automated e2e (admin create → list)

| Item | Location |
|---|---|
| Spec | [`apps/admin/e2e/products.spec.ts`](../apps/admin/e2e/products.spec.ts) |
| Runner config | [`apps/admin/playwright.config.ts`](../apps/admin/playwright.config.ts) |
| Command | `make test-admin-e2e` (`npm --prefix apps/admin run test:e2e`) |
| Scenario intent | Open `/products`, create a product in the dialog, assert title/handle appear in the table without a full-page navigation away from `/products` |

### Preconditions

1. PostgreSQL + Redis up (`make db-start`), migrations applied.
2. API listening on `http://127.0.0.1:3000` (`make run-api`).
3. Node deps installed under `apps/admin`.

### CI status

Playwright is **not** a required job in `.github/workflows/ci.yml` (see
`docs/ci-contract.md`). Workspace Rust tests and the admin production build **are**.

## Hosted / public-URL e2e

**Status:** blocked.

**Blocker:** No public application URL is published yet. Coolify compose and deployment
notes exist (`docker-compose.coolify.yml`, `docs/deployment.md`), but Chapter 19 did not
finish with a stable public API/admin hostname to point Playwright or a mentor browser at.

**Repeatable manual browser path (local, until the public URL lands):**

1. `make db-start` then `make db-migrate` (or deploy-shaped `make db-migrate-deploy` on a
   disposable DB when verifying Refinery).
2. `make run-api` and `make run-admin`.
3. Open `http://localhost:5173/products`.
4. Create a product; confirm it appears in the list.
5. Optionally hit `http://127.0.0.1:3000/health` and
   `http://127.0.0.1:3000/docs/scalar`.

When a public URL exists, update `docs/deployment.md` and this file with the URL and
replace this blocker note with a recorded Playwright or mentor browser pass against that
host.
