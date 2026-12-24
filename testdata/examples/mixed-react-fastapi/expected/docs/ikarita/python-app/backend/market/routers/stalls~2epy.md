---
type: Part
title: "FastAPI router backend/market/routers/stalls.py"
description: "Lists the stalls of the market."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `backend`](../../../backend.md) › [folder `backend/market`](../../market.md) › [folder `backend/market/routers`](../routers.md) › FastAPI router `backend/market/routers/stalls.py`

# FastAPI router `backend/market/routers/stalls.py`

- Kind: FastAPI router
- Code: [`backend/market/routers/stalls.py`](../../../../../../backend/market/routers/stalls.py)

## What it does

> Lists the stalls of the market.

## Entry points and pages

- REST `GET /api/v1/stalls/` · [`backend/market/routers/stalls.py:8`](../../../../../../backend/market/routers/stalls.py#L8)
- REST `GET /api/v1/stalls/{stall_id}` · [`backend/market/routers/stalls.py:13`](../../../../../../backend/market/routers/stalls.py#L13)

## Uses

None.

## Used by

- [website `frontend`](../../../../js-app/frontend.md) · approximate · 1 relation of a part inside · [`frontend/src/stalls.ts:3`](../../../../../../frontend/src/stalls.ts#L3)
- [Python file `backend/market/main.py`](../main~2epy.md) · exact · import · [`backend/market/main.py:5`](../../../../../../backend/market/main.py#L5)

## Neighbours

```mermaid
flowchart TB
  js_app__frontend("website frontend"):::outside
  python_app__backend__market__main_T2epy["Python file main.py"]:::outside
  python_app__backend__market__routers__stalls_T2epy["FastAPI router stalls.py"]:::this
  js_app__frontend -.-> python_app__backend__market__routers__stalls_T2epy
  python_app__backend__market__main_T2epy --> python_app__backend__market__routers__stalls_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
