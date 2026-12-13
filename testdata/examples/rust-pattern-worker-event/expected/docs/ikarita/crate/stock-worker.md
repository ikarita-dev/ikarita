---
type: Part
title: "crate stock-worker"
description: "The Worker that keeps the stock of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `stock-worker`

# crate `stock-worker`

- Kind: crate
- Output: Worker
- Code: [`src/lib.rs`](../../../src/lib.rs)
- Tags: `worker`

## What it does

> The Worker that keeps the stock of the shop.

## Entry points and pages

- Worker `fetch` · [`src/lib.rs:12`](../../../src/lib.rs#L12)
- Worker `queue` · [`src/lib.rs:34`](../../../src/lib.rs#L34)
- Worker `scheduled` · [`src/lib.rs:28`](../../../src/lib.rs#L28)

## Uses

- [KV namespace `STOCK`](../data-store/kv-+stock.md) · exact · binding `STOCK` · [`src/lib.rs:22`](../../../src/lib.rs#L22)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__stock_worker("crate stock-worker · Worker"):::this
  data_store__kv__Pstock[("KV namespace STOCK")]
  crate__stock_worker --> data_store__kv__Pstock
  classDef this stroke-width:3px
```
