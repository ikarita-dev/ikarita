---
type: Part
title: "crate items-worker"
description: "The Worker that keeps the items."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `items-worker`

# crate `items-worker`

- Kind: crate
- Output: Worker
- Code: [`src/lib.rs`](../../../src/lib.rs)
- Tags: `worker`

## What it does

> The Worker that keeps the items.

## Entry points and pages

- REST `ANY /health` · [`src/lib.rs:21`](../../../src/lib.rs#L21)
- REST `DELETE /api/items/:id` · [`src/lib.rs:20`](../../../src/lib.rs#L20)
- REST `GET /api/items` · [module `items-worker::items`](items-worker/items.md) · [`src/lib.rs:17`](../../../src/lib.rs#L17)
- REST `GET /api/items/:id` · [module `items-worker::items`](items-worker/items.md) · [`src/lib.rs:19`](../../../src/lib.rs#L19)
- REST `POST /api/items` · [module `items-worker::items`](items-worker/items.md) · [`src/lib.rs:18`](../../../src/lib.rs#L18)
- Worker `fetch` · [`src/lib.rs:14`](../../../src/lib.rs#L14)

## Uses

- [Vite website `web`](../js-app/web.md) · exact · serves `web/dist` · [`wrangler.toml:6`](../../../wrangler.toml#L6)

## Used by

- [Vite website `web`](../js-app/web.md) · approximate · 1 relation of a part inside · [`web/src/app.ts:4`](../../../web/src/app.ts#L4)

## Neighbours

```mermaid
flowchart TB
  crate__items_worker("crate items-worker · Worker"):::this
  js_app__web("Vite website web")
  crate__items_worker --> js_app__web
  js_app__web -.-> crate__items_worker
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__web("Vite website web"):::outside
  subgraph crate__items_worker ["crate items-worker · Worker"]
    crate__items_worker__admin["module admin"]
    crate__items_worker__items["module items"]
  end
  js_app__web -.-> crate__items_worker__items
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `items-worker::admin`](items-worker/admin.md) · The pages of the administrators. · uses 0, used by 0
- [module `items-worker::items`](items-worker/items.md) · Lists, adds and shows the items. · uses 0, used by 1
