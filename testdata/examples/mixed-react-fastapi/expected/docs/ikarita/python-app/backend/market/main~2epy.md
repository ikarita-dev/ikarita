---
type: Part
title: "Python file backend/market/main.py"
description: "Starts the API and serves the pages."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `backend`](../../backend.md) › [folder `backend/market`](../market.md) › Python file `backend/market/main.py`

# Python file `backend/market/main.py`

- Kind: Python file
- Code: [`backend/market/main.py`](../../../../../backend/market/main.py)

## What it does

> Starts the API and serves the pages.

## Entry points and pages

- REST `GET /{rest:path}` · [`backend/market/main.py:13`](../../../../../backend/market/main.py#L13)

## Uses

- [Python file `backend/market/config.py`](config~2epy.md) · exact · import · [`backend/market/main.py:4`](../../../../../backend/market/main.py#L4)
- [folder `backend/market/routers`](routers.md) · exact · 2 relations of parts inside · [`backend/market/main.py:5`](../../../../../backend/market/main.py#L5)

## Used by

None.

## Addresses to check

- `/api/v1/carts/{cart_id}/items`, `/api/v1/stalls/`, `/api/v1/stalls/{stall_id}`, `/{rest:path}`

## Neighbours

```mermaid
flowchart TB
  python_app__backend__market__config_T2epy["Python file config.py"]
  python_app__backend__market__main_T2epy["Python file main.py"]:::this
  python_app__backend__market__routers["folder routers"]
  python_app__backend__market__main_T2epy --> python_app__backend__market__config_T2epy
  python_app__backend__market__main_T2epy --> python_app__backend__market__routers
  classDef this stroke-width:3px
```
