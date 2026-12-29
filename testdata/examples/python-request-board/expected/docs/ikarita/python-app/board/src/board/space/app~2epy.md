---
type: Part
title: "Python file board/src/board/space/app.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [FastAPI app `board`](../../../../board.md) › [folder `board/src`](../../../src.md) › [folder `board/src/board`](../../board.md) › [folder `board/src/board/space`](../space.md) › Python file `board/src/board/space/app.py`

# Python file `board/src/board/space/app.py`

- Kind: Python file
- Code: [`board/src/board/space/app.py`](../../../../../../../board/src/board/space/app.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Python file `board/src/board/server.py`](../server~2epy.md) · exact · import · [`board/src/board/space/app.py:3`](../../../../../../../board/src/board/space/app.py#L3)
- [Python file `board/src/board/space/accounts.py`](accounts~2epy.md) · exact · import · [`board/src/board/space/app.py:4`](../../../../../../../board/src/board/space/app.py#L4)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Addresses to check

- `/welcome`

## Neighbours

```mermaid
flowchart TB
  python_app__board__src__board__server_T2epy["Python file server.py"]:::outside
  python_app__board__src__board__space__accounts_T2epy["Python file accounts.py"]
  python_app__board__src__board__space__app_T2epy["Python file app.py"]:::this
  python_app__board__src__board__space__app_T2epy --> python_app__board__src__board__server_T2epy
  python_app__board__src__board__space__app_T2epy --> python_app__board__src__board__space__accounts_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
