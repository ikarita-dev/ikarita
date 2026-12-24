---
type: Part
title: "folder frontend/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Vite website `frontend`](../frontend.md) › folder `frontend/src`

# folder `frontend/src`

- Kind: folder
- Code: [`frontend/src/main.tsx`](../../../../frontend/src/main.tsx)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [FastAPI app `backend`](../../python-app/backend.md) · approximate · 1 relation of a part inside · [`frontend/src/tickets.ts:2`](../../../../frontend/src/tickets.ts#L2)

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

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  python_app__backend("FastAPI app backend · website"):::outside
  subgraph js_app__frontend__src ["folder src"]
    js_app__frontend__src__main_T2etsx["TypeScript file main.tsx"]
    js_app__frontend__src__tickets_T2ets["TypeScript file tickets.ts"]
  end
  js_app__frontend__src__main_T2etsx --> js_app__frontend__src__tickets_T2ets
  js_app__frontend__src__tickets_T2ets -.-> python_app__backend
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [TypeScript file `frontend/src/main.tsx`](src/main~2etsx.md) · Starts the pages of the desk. · uses 1, used by 0

### Row 2

- [TypeScript file `frontend/src/tickets.ts`](src/tickets~2ets.md) · No description yet. · uses 1, used by 1
