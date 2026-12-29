---
type: Part
title: "folder backend/market"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `backend`](../backend.md) › folder `backend/market`

# folder `backend/market`

- Kind: folder
- Code: [`backend/market/__init__.py`](../../../../backend/market/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /api/v1/stalls/` · [FastAPI router `backend/market/routers/stalls.py`](market/routers/stalls~2epy.md) · [`backend/market/routers/stalls.py:8`](../../../../backend/market/routers/stalls.py#L8)
- REST `GET /api/v1/stalls/{stall_id}` · [FastAPI router `backend/market/routers/stalls.py`](market/routers/stalls~2epy.md) · [`backend/market/routers/stalls.py:13`](../../../../backend/market/routers/stalls.py#L13)
- REST `GET /{rest:path}` · [Python file `backend/market/main.py`](market/main~2epy.md) · [`backend/market/main.py:13`](../../../../backend/market/main.py#L13)
- REST `POST /api/v1/carts/{cart_id}/items` · [FastAPI router `backend/market/routers/carts.py`](market/routers/carts~2epy.md) · [`backend/market/routers/carts.py:8`](../../../../backend/market/routers/carts.py#L8)

## Uses

None.

## Used by

- [website `frontend`](../../js-app/frontend.md) · approximate · 2 relations of parts inside · [`frontend/src/cart.ts:3`](../../../../frontend/src/cart.ts#L3)

## Addresses to check

- `main.py`: `/api/v1/carts/{cart_id}/items`, `/api/v1/stalls/`, `/api/v1/stalls/{stall_id}`, `/{rest:path}`

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::outside
  python_app__backend__market["folder market"]:::this
  js_app__frontend -.-> python_app__backend__market
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::outside
  subgraph python_app__backend__market ["folder market"]
    python_app__backend__market__config_T2epy["Python file config.py"]
    python_app__backend__market__main_T2epy["Python file main.py"]
    python_app__backend__market__routers["folder routers"]
  end
  js_app__frontend -.-> python_app__backend__market__routers
  python_app__backend__market__main_T2epy --> python_app__backend__market__config_T2epy
  python_app__backend__market__main_T2epy --> python_app__backend__market__routers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `backend/market/main.py`](market/main~2epy.md) · Starts the API and serves the pages. · uses 2, used by 0

### Row 2

- [Python file `backend/market/config.py`](market/config~2epy.md) · The settings of the API. · uses 0, used by 1
- [folder `backend/market/routers`](market/routers.md) · No description yet. · uses 0, used by 2
