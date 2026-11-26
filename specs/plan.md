# Implementation Plan: Compatibility Adapter

**Date**: 2026-11-25
**Input**: [compatibility-prd.md](compatibility-prd.md) + [compatibility-adr.md](compatibility-adr.md)
**Status**: Chapter 16 slice complete (fixture + adapter + boundary tests)

## Summary

Map one external product fixture into native `NewProduct` through a catalog adapter.
Native create contracts stay unchanged. No public partner API in this chapter.

## Mapping

| External | Native |
|---|---|
| `name` | `title` |
| `slug` | `handle` |
| `price` | `price_cents` |
| `stock` | `inventory_quantity` |
| `is_visible` | `published` |

Fixture: `fixtures/external-product.json`  
Adapter: `packages/catalog/src/compatibility.rs` → `adapt_external_product`

## Boundaries

- Adapter tests load the external fixture and prove mapping.
- Native tests (`service.rs`, API, DAL) do not mention external keys.
- No HTTP compatibility route, GraphQL proxy, or native-handler pollution yet.

## Out Of Scope (still)

- Public API clone of another platform
- Passthrough GraphQL proxy
- Compatibility behavior inside native handlers
- Broad adapter coverage beyond one fixture
- Guard-skills / deployment
