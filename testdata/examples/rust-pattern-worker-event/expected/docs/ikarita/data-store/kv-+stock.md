---
type: Part
title: "KV namespace STOCK"
description: "KV namespace: binding `STOCK`."
x-ikarita-format: "1"
---

[Map](../README.md) › KV namespace `STOCK`

# KV namespace `STOCK`

- Kind: KV namespace
- Code: [`wrangler.toml:6`](../../../wrangler.toml#L6)

## Used for

- [crate `stock-worker`](../crate/stock-worker.md): The Worker that keeps the stock of the shop. Binding `STOCK`.

## What it does

- Binding: `STOCK`
- Worker: `stock-worker`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `stock-worker`](../crate/stock-worker.md) · exact · binding `STOCK` · [`src/lib.rs:22`](../../../src/lib.rs#L22)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__stock_worker("crate stock-worker · Worker")
  data_store__kv__Pstock[("KV namespace STOCK")]:::this
  crate__stock_worker --> data_store__kv__Pstock
  classDef this stroke-width:3px
```
