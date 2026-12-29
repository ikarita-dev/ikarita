---
type: Part
title: "FastAPI router board/src/board/routes/help_pages.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [FastAPI app `board`](../../../../board.md) › [folder `board/src`](../../../src.md) › [folder `board/src/board`](../../board.md) › [folder `board/src/board/routes`](../routes.md) › FastAPI router `board/src/board/routes/help_pages.py`

# FastAPI router `board/src/board/routes/help_pages.py`

- Kind: FastAPI router
- Code: [`board/src/board/routes/help_pages.py`](../../../../../../../board/src/board/routes/help_pages.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /v1/help/words` · [`board/src/board/routes/help_pages.py:9`](../../../../../../../board/src/board/routes/help_pages.py#L9)

## Uses

- [Python file `board/src/board/deps.py`](../deps~2epy.md) · exact · import · [`board/src/board/routes/help_pages.py:3`](../../../../../../../board/src/board/routes/help_pages.py#L3)

## Used by

- [Python file `board/src/board/server.py`](../server~2epy.md) · exact · import · [`board/src/board/server.py:6`](../../../../../../../board/src/board/server.py#L6)

## Neighbours

```mermaid
flowchart TB
  python_app__board__src__board__deps_T2epy["Python file deps.py"]:::outside
  python_app__board__src__board__routes__help_Upages_T2epy["FastAPI router help_pages.py"]:::this
  python_app__board__src__board__server_T2epy["Python file server.py"]:::outside
  python_app__board__src__board__routes__help_Upages_T2epy --> python_app__board__src__board__deps_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__routes__help_Upages_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
