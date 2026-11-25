# API Docs

Generated REST and GraphQL contracts live beside this file. Written docs explain
setup and decisions; this page only points at the machine-readable sources of truth.

## Generated artifacts

| Artifact | What it is | How to refresh |
|---|---|---|
| [`docs/generated/openapi.json`](generated/openapi.json) | OpenAPI 3 contract for health, product REST, import-job REST, and related routes | `make docs-api` |
| [`docs/generated/schema.graphql`](generated/schema.graphql) | GraphQL SDL exported from the running schema definition | `make docs-api` |

Do **not** hand-edit either file. Change handlers / GraphQL types, then regenerate.

## Local OpenAPI UI

With the API running (`make run-api` or `make start`):

- Open [http://127.0.0.1:3000/docs/scalar](http://127.0.0.1:3000/docs/scalar)

Scalar is served from the same OpenAPI document written to `docs/generated/openapi.json`.

## GraphQL

- Endpoint: `POST /graphql`
- Human walkthrough and curl examples: [`docs/graphql.md`](graphql.md)
- Checked-in SDL used by reviews: [`apps/api/schema.graphql`](../apps/api/schema.graphql) (kept in sync by `make docs-api`)

## Commands

| Target | Purpose |
|---|---|
| `make docs-api` | Regenerate `docs/generated/openapi.json` and `docs/generated/schema.graphql` |
| `make docs-api-check` | Fail if those artifacts (or `apps/api/schema.graphql`) are stale |

CI runs `make docs-api-check` so drift cannot merge silently.

## Written docs (intent, not contract)

| Doc | Question it answers |
|---|---|
| [`docs/setup.md`](setup.md) | How do I get a mentor-ready local environment? |
| [`docs/architecture.md`](architecture.md) | Why is the system shaped this way? |
| [`docs/commands.md`](commands.md) | Which Make targets exist? |
| [`docs/operations.md`](operations.md) | How do I run, watch, and recover day to day? |
