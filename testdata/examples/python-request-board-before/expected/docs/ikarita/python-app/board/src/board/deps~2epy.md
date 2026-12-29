---
type: Part
title: "Python file board/src/board/deps.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `board`](../../../board.md) › [folder `board/src`](../../src.md) › [folder `board/src/board`](../board.md) › Python file `board/src/board/deps.py`

# Python file `board/src/board/deps.py`

- Kind: Python file
- Code: [`board/src/board/deps.py`](../../../../../../board/src/board/deps.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Python file `board/src/board/server.py`](server~2epy.md) · exact · import · [`board/src/board/server.py:5`](../../../../../../board/src/board/server.py#L5)
- [folder `board/src/board/routes`](routes.md) · exact · 1 relation of a part inside · [`board/src/board/routes/help_pages.py:3`](../../../../../../board/src/board/routes/help_pages.py#L3)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/v1/help/words`, `/v1/notes`, `/v1/notes/{note}`

## Neighbours

```mermaid
flowchart TB
  python_app__board__src__board__deps_T2epy["Python file deps.py"]:::this
  python_app__board__src__board__server_T2epy["Python file server.py"]
  python_app__board__src__board__routes["folder routes"]
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__deps_T2epy
  python_app__board__src__board__routes --> python_app__board__src__board__deps_T2epy
  classDef this stroke-width:3px
```
