---
type: Part
title: "FastAPI router backend/market/routers/carts.py"
description: "Keeps the cart of a visitor."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `backend`](../../../backend.md) › [folder `backend/market`](../../market.md) › [folder `backend/market/routers`](../routers.md) › FastAPI router `backend/market/routers/carts.py`

# FastAPI router `backend/market/routers/carts.py`

- Kind: FastAPI router
- Code: [`backend/market/routers/carts.py`](../../../../../../backend/market/routers/carts.py)

## What it does

> Keeps the cart of a visitor.

## Entry points and pages

- REST `POST /api/v1/carts/{cart_id}/items` · [`backend/market/routers/carts.py:8`](../../../../../../backend/market/routers/carts.py#L8)

## Uses

None.

## Used by

- [website `frontend`](../../../../js-app/frontend.md) · approximate · 1 relation of a part inside · [`frontend/src/cart.ts:3`](../../../../../../frontend/src/cart.ts#L3)
- [Python file `backend/market/main.py`](../main~2epy.md) · exact · import · [`backend/market/main.py:5`](../../../../../../backend/market/main.py#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::outside
  python_app__backend__market__main_T2epy["Python file main.py"]:::outside
  python_app__backend__market__routers__carts_T2epy["FastAPI router carts.py"]:::this
  js_app__frontend -.-> python_app__backend__market__routers__carts_T2epy
  python_app__backend__market__main_T2epy --> python_app__backend__market__routers__carts_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
