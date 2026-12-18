---
type: Part
title: "module items-worker::items"
description: "Lists, adds and shows the items."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `items-worker`](../items-worker.md) › module `items-worker::items`

# module `items-worker::items`

- Kind: module
- Code: [`src/items.rs`](../../../../src/items.rs)

## What it does

> Lists, adds and shows the items.

## Entry points and pages

- REST `GET /api/items` · [`src/lib.rs:17`](../../../../src/lib.rs#L17)
- REST `GET /api/items/:id` · [`src/lib.rs:19`](../../../../src/lib.rs#L19)
- REST `POST /api/items` · [`src/lib.rs:18`](../../../../src/lib.rs#L18)

## Uses

None.

## Used by

- [Vite website `web`](../../js-app/web.md) · approximate · 1 relation of a part inside · [`web/src/app.ts:4`](../../../../web/src/app.ts#L4)

## Neighbours

```mermaid
flowchart TB
  js_app__web("Vite website web"):::outside
  crate__items_worker__items["module items"]:::this
  js_app__web -.-> crate__items_worker__items
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
