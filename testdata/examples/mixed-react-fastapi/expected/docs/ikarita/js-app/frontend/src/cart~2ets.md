---
type: Part
title: "TypeScript file frontend/src/cart.ts"
description: "Puts an item in the cart."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [website `frontend`](../../frontend.md) › [folder `frontend/src`](../src.md) › TypeScript file `frontend/src/cart.ts`

# TypeScript file `frontend/src/cart.ts`

- Kind: TypeScript file
- Code: [`frontend/src/cart.ts`](../../../../../frontend/src/cart.ts)

## What it does

> Puts an item in the cart.

## Entry points and pages

None.

## Uses

- [FastAPI app `backend`](../../../python-app/backend.md) · approximate · 1 relation of a part inside · [`frontend/src/cart.ts:3`](../../../../../frontend/src/cart.ts#L3)

## Used by

- [TypeScript file `frontend/src/main.ts`](main~2ets.md) · exact · import · [`frontend/src/main.ts:3`](../../../../../frontend/src/main.ts#L3)

## Neighbours

```mermaid
flowchart TB
  js_app__frontend__src__cart_T2ets["TypeScript file cart.ts"]:::this
  js_app__frontend__src__main_T2ets["TypeScript file main.ts"]
  python_app__backend("FastAPI app backend · website"):::outside
  js_app__frontend__src__cart_T2ets -.-> python_app__backend
  js_app__frontend__src__main_T2ets --> js_app__frontend__src__cart_T2ets
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
