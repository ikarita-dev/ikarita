---
type: Part
title: "Python file board/src/board/server.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `board`](../../../board.md) › [folder `board/src`](../../src.md) › [folder `board/src/board`](../board.md) › Python file `board/src/board/server.py`

# Python file `board/src/board/server.py`

- Kind: Python file
- Code: [`board/src/board/server.py`](../../../../../../board/src/board/server.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /v1/notes/{note}` · [`board/src/board/server.py:39`](../../../../../../board/src/board/server.py#L39)
- REST `GET /v1/health` · [`board/src/board/server.py:25`](../../../../../../board/src/board/server.py#L25)
- REST `GET /v1/notes` · [`board/src/board/server.py:30`](../../../../../../board/src/board/server.py#L30)
- REST `GET /v1/search` · [`board/src/board/server.py:44`](../../../../../../board/src/board/server.py#L44)
- REST `POST /v1/notes` · [`board/src/board/server.py:34`](../../../../../../board/src/board/server.py#L34)

## Uses

- [Python file `board/src/board/db.py`](db~2epy.md) · exact · import · [`board/src/board/server.py:4`](../../../../../../board/src/board/server.py#L4)
- [Python file `board/src/board/deps.py`](deps~2epy.md) · exact · import · [`board/src/board/server.py:5`](../../../../../../board/src/board/server.py#L5)
- [Python file `board/src/board/store.py`](store~2epy.md) · exact · import · [`board/src/board/server.py:3`](../../../../../../board/src/board/server.py#L3)
- [folder `board/src/board/routes`](routes.md) · exact · 1 relation of a part inside · [`board/src/board/server.py:6`](../../../../../../board/src/board/server.py#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [Python file `board/src/board/main.py`](main~2epy.md) · exact · import · [`board/src/board/main.py:3`](../../../../../../board/src/board/main.py#L3)
- [folder `board/src/board/space`](space.md) · exact · 2 relations of parts inside · [`board/src/board/space/accounts.py:4`](../../../../../../board/src/board/space/accounts.py#L4)

## Addresses to check

- `/v1/health`, `/v1/help/words`, `/v1/notes`, `/v1/notes/{note}`, `/v1/search`

## Neighbours

```mermaid
flowchart TB
  python_app__board__src__board__db_T2epy["Python file db.py"]
  python_app__board__src__board__deps_T2epy["Python file deps.py"]
  python_app__board__src__board__main_T2epy["Python file main.py"]
  python_app__board__src__board__server_T2epy["Python file server.py"]:::this
  python_app__board__src__board__store_T2epy["Python file store.py"]
  python_app__board__src__board__routes["folder routes"]
  python_app__board__src__board__space["folder space"]
  python_app__board__src__board__main_T2epy --> python_app__board__src__board__server_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__db_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__deps_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__store_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__routes
  python_app__board__src__board__space --> python_app__board__src__board__server_T2epy
  classDef this stroke-width:3px
```
