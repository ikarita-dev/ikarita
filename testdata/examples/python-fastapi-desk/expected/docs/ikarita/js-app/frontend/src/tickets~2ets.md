---
type: Part
title: "TypeScript file frontend/src/tickets.ts"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Vite website `frontend`](../../frontend.md) › [folder `frontend/src`](../src.md) › TypeScript file `frontend/src/tickets.ts`

# TypeScript file `frontend/src/tickets.ts`

- Kind: TypeScript file
- Code: [`frontend/src/tickets.ts`](../../../../../frontend/src/tickets.ts)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [FastAPI app `backend`](../../../python-app/backend.md) · approximate · 1 relation of a part inside · [`frontend/src/tickets.ts:2`](../../../../../frontend/src/tickets.ts#L2)

## Used by

- [TypeScript file `frontend/src/main.tsx`](main~2etsx.md) · exact · import · [`frontend/src/main.tsx:2`](../../../../../frontend/src/main.tsx#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__frontend__src__main_T2etsx["TypeScript file main.tsx"]
  js_app__frontend__src__tickets_T2ets["TypeScript file tickets.ts"]:::this
  python_app__backend("FastAPI app backend · website"):::outside
  js_app__frontend__src__main_T2etsx --> js_app__frontend__src__tickets_T2ets
  js_app__frontend__src__tickets_T2ets -.-> python_app__backend
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
