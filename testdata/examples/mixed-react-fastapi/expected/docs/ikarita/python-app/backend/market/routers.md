---
type: Part
title: "folder backend/market/routers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `backend`](../../backend.md) › [folder `backend/market`](../market.md) › folder `backend/market/routers`

# folder `backend/market/routers`

- Kind: folder
- Code: [`backend/market/routers/__init__.py`](../../../../../backend/market/routers/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/v1/stalls/` · [FastAPI router `backend/market/routers/stalls.py`](routers/stalls~2epy.md) · [`backend/market/routers/stalls.py:8`](../../../../../backend/market/routers/stalls.py#L8)
- REST `GET /api/v1/stalls/{stall_id}` · [FastAPI router `backend/market/routers/stalls.py`](routers/stalls~2epy.md) · [`backend/market/routers/stalls.py:13`](../../../../../backend/market/routers/stalls.py#L13)
- REST `POST /api/v1/carts/{cart_id}/items` · [FastAPI router `backend/market/routers/carts.py`](routers/carts~2epy.md) · [`backend/market/routers/carts.py:8`](../../../../../backend/market/routers/carts.py#L8)

## Uses

None.

## Used by

- [website `frontend`](../../../js-app/frontend.md) · approximate · 2 relations of parts inside · [`frontend/src/cart.ts:3`](../../../../../frontend/src/cart.ts#L3)
- [Python file `backend/market/main.py`](main~2epy.md) · exact · 2 relations of parts inside · [`backend/market/main.py:5`](../../../../../backend/market/main.py#L5)

## Addresses to check

- `carts.py`: `/api/v1/carts/{cart_id}/items`
- `stalls.py`: `/api/v1/stalls/`, `/api/v1/stalls/{stall_id}`

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::outside
  python_app__backend__market__main_T2epy["Python file main.py"]
  python_app__backend__market__routers["folder routers"]:::this
  js_app__frontend -.-> python_app__backend__market__routers
  python_app__backend__market__main_T2epy --> python_app__backend__market__routers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::outside
  python_app__backend__market__main_T2epy["Python file main.py"]:::outside
  subgraph python_app__backend__market__routers ["folder routers"]
    python_app__backend__market__routers__carts_T2epy["FastAPI router carts.py"]
    python_app__backend__market__routers__stalls_T2epy["FastAPI router stalls.py"]
  end
  js_app__frontend -.-> python_app__backend__market__routers__carts_T2epy
  js_app__frontend -.-> python_app__backend__market__routers__stalls_T2epy
  python_app__backend__market__main_T2epy --> python_app__backend__market__routers__carts_T2epy
  python_app__backend__market__main_T2epy --> python_app__backend__market__routers__stalls_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [FastAPI router `backend/market/routers/carts.py`](routers/carts~2epy.md) · Keeps the cart of a visitor. · uses 0, used by 2
- [FastAPI router `backend/market/routers/stalls.py`](routers/stalls~2epy.md) · Lists the stalls of the market. · uses 0, used by 2
