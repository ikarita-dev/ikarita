---
type: Part
title: "FastAPI app backend"
description: "The API of a market."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `backend`

# FastAPI app `backend`

- Kind: FastAPI app
- Output: website
- Code: [`backend/pyproject.toml`](../../../backend/pyproject.toml)
- Tags: `fastapi`

## What it does

The `description` in `pyproject.toml`: The API of a market.

## Entry points and pages

- REST `GET /api/v1/stalls/` · [FastAPI router `backend/market/routers/stalls.py`](backend/market/routers/stalls~2epy.md) · [`backend/market/routers/stalls.py:8`](../../../backend/market/routers/stalls.py#L8)
- REST `GET /api/v1/stalls/{stall_id}` · [FastAPI router `backend/market/routers/stalls.py`](backend/market/routers/stalls~2epy.md) · [`backend/market/routers/stalls.py:13`](../../../backend/market/routers/stalls.py#L13)
- REST `GET /{rest:path}` · [Python file `backend/market/main.py`](backend/market/main~2epy.md) · [`backend/market/main.py:13`](../../../backend/market/main.py#L13)
- REST `POST /api/v1/carts/{cart_id}/items` · [FastAPI router `backend/market/routers/carts.py`](backend/market/routers/carts~2epy.md) · [`backend/market/routers/carts.py:8`](../../../backend/market/routers/carts.py#L8)

## Uses

None.

## Used by

- [website `frontend`](../js-app/frontend.md) · approximate · 2 relations of parts inside · [`frontend/src/cart.ts:3`](../../../frontend/src/cart.ts#L3)

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("website frontend")
  python_app__backend("FastAPI app backend · website"):::this
  js_app__frontend -.-> python_app__backend
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::outside
  subgraph python_app__backend ["FastAPI app backend · website"]
    python_app__backend__market["folder market"]
  end
  js_app__frontend -.-> python_app__backend__market
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `backend/market`](backend/market.md) · No description yet. · uses 0, used by 1
