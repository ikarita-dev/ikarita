---
type: Part
title: "crate shop-worker"
description: "The Worker of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-worker`

# crate `shop-worker`

- Kind: crate
- Output: Worker
- Code: [`crates/shop-worker/src/lib.rs`](../../../crates/shop-worker/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker of the shop.

## Entry points and pages

None.

## Uses

- [Vite website `web`](../js-app/web.md) · exact · serves `web/dist` · [`wrangler.jsonc:5`](../../../wrangler.jsonc#L5)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shop_worker("crate shop-worker · Worker"):::this
  js_app__web("Vite website web · website")
  crate__shop_worker --> js_app__web
  classDef this stroke-width:3px
```
