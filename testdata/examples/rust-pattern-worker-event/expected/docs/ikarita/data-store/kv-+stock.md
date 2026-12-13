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

## What it does

- Binding: `STOCK`
- Worker: `stock-worker`
- Wrangler file: [`wrangler.toml`](../../../wrangler.toml)

## Uses

None at this level.

## Used by

- [crate `stock-worker`](../crate/stock-worker.md) · exact · binding `STOCK` · [`src/lib.rs:22`](../../../src/lib.rs#L22)

## Neighbours

```mermaid
flowchart TB
  crate__stock_worker("crate stock-worker · Worker")
  data_store__kv__Pstock[("KV namespace STOCK")]:::this
  crate__stock_worker --> data_store__kv__Pstock
  classDef this stroke-width:3px
```
