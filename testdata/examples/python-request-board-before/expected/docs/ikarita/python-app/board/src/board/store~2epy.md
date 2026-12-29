---
type: Part
title: "Python file board/src/board/store.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `board`](../../../board.md) › [folder `board/src`](../../src.md) › [folder `board/src/board`](../board.md) › Python file `board/src/board/store.py`

# Python file `board/src/board/store.py`

- Kind: Python file
- Code: [`board/src/board/store.py`](../../../../../../board/src/board/store.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Python file `board/src/board/server.py`](server~2epy.md) · exact · import · [`board/src/board/server.py:3`](../../../../../../board/src/board/server.py#L3)
- [folder `board/src/board/space`](space.md) · exact · 1 relation of a part inside · [`board/src/board/space/accounts.py:3`](../../../../../../board/src/board/space/accounts.py#L3)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/v1/notes`, `/v1/notes/{note}`, `/v1/search`, `/welcome`

## Neighbours

```mermaid
flowchart TB
  python_app__board__src__board__server_T2epy["Python file server.py"]
  python_app__board__src__board__store_T2epy["Python file store.py"]:::this
  python_app__board__src__board__space["folder space"]
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__store_T2epy
  python_app__board__src__board__space --> python_app__board__src__board__store_T2epy
  classDef this stroke-width:3px
```
