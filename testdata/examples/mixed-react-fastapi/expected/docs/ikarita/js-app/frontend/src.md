---
type: Part
title: "folder frontend/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [website `frontend`](../frontend.md) › folder `frontend/src`

# folder `frontend/src`

- Kind: folder
- Code: [`frontend/src/cart.ts`](../../../../frontend/src/cart.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [FastAPI app `backend`](../../python-app/backend.md) · approximate · 2 relations of parts inside · [`frontend/src/cart.ts:3`](../../../../frontend/src/cart.ts#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__frontend__src["folder src"]:::this
  python_app__backend("FastAPI app backend · website"):::outside
  js_app__frontend__src -.-> python_app__backend
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  python_app__backend("FastAPI app backend · website"):::outside
  subgraph js_app__frontend__src ["folder src"]
    js_app__frontend__src__cart_T2ets["TypeScript file cart.ts"]
    js_app__frontend__src__main_T2ets["TypeScript file main.ts"]
    js_app__frontend__src__stalls_T2ets["TypeScript file stalls.ts"]
  end
  js_app__frontend__src__cart_T2ets -.-> python_app__backend
  js_app__frontend__src__main_T2ets --> js_app__frontend__src__cart_T2ets
  js_app__frontend__src__main_T2ets --> js_app__frontend__src__stalls_T2ets
  js_app__frontend__src__stalls_T2ets -.-> python_app__backend
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `frontend/src/main.ts`](src/main~2ets.md) · Starts the page of the market. · uses 2, used by 0

### Row 2

- [TypeScript file `frontend/src/cart.ts`](src/cart~2ets.md) · Puts an item in the cart. · uses 1, used by 1
- [TypeScript file `frontend/src/stalls.ts`](src/stalls~2ets.md) · Asks for the stalls and shows them. · uses 1, used by 1
