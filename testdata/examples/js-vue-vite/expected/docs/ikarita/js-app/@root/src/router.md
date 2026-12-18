---
type: Part
title: "folder src/router"
description: "The routes of the shop: each path and its view."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `shop-front`](../../@root.md) › [folder `src`](../src.md) › folder `src/router`

# folder `src/router`

- Kind: folder
- Code: [`src/router/index.ts`](../../../../../src/router/index.ts)

## What it does

> The routes of the shop: each path and its view.

## Entry points and pages

None.

## Uses

None.

## Used by

- [TypeScript file `src/main.ts`](main~2ets.md) · exact · 1 relation of a part inside · [`src/main.ts:5`](../../../../../src/main.ts#L5)

## Neighbours

```mermaid
flowchart TB
  js_app___Aroot__src__main_T2ets["TypeScript file main.ts"]
  js_app___Aroot__src__router["folder router"]:::this
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__router
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app___Aroot__src__main_T2ets["TypeScript file main.ts"]:::outside
  subgraph js_app___Aroot__src__router ["folder router"]
    js_app___Aroot__src__router__index_T2ets["TypeScript file index.ts"]
  end
  js_app___Aroot__src__main_T2ets --> js_app___Aroot__src__router__index_T2ets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `src/router/index.ts`](router/index~2ets.md) · The routes of the shop: each path and its view. · uses 0, used by 1
