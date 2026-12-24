---
type: Part
title: "TypeScript file frontend/src/stalls.ts"
description: "Asks for the stalls and shows them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [website `frontend`](../../frontend.md) › [folder `frontend/src`](../src.md) › TypeScript file `frontend/src/stalls.ts`

# TypeScript file `frontend/src/stalls.ts`

- Kind: TypeScript file
- Code: [`frontend/src/stalls.ts`](../../../../../frontend/src/stalls.ts)

## What it does

> Asks for the stalls and shows them.

## Entry points and pages

None.

## Uses

- [FastAPI app `backend`](../../../python-app/backend.md) · approximate · 1 relation of a part inside · [`frontend/src/stalls.ts:3`](../../../../../frontend/src/stalls.ts#L3)

## Used by

- [TypeScript file `frontend/src/main.ts`](main~2ets.md) · exact · import · [`frontend/src/main.ts:2`](../../../../../frontend/src/main.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__frontend__src__main_T2ets["TypeScript file main.ts"]
  js_app__frontend__src__stalls_T2ets["TypeScript file stalls.ts"]:::this
  python_app__backend("FastAPI app backend · website"):::outside
  js_app__frontend__src__main_T2ets --> js_app__frontend__src__stalls_T2ets
  js_app__frontend__src__stalls_T2ets -.-> python_app__backend
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
