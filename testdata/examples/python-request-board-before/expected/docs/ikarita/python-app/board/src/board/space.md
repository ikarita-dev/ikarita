---
type: Part
title: "folder board/src/board/space"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `board`](../../../board.md) › [folder `board/src`](../../src.md) › [folder `board/src/board`](../board.md) › folder `board/src/board/space`

# folder `board/src/board/space`

- Kind: folder
- Code: [`board/src/board/space/__init__.py`](../../../../../../board/src/board/space/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /welcome` · [Python file `board/src/board/space/accounts.py`](space/accounts~2epy.md) · [`board/src/board/space/accounts.py:9`](../../../../../../board/src/board/space/accounts.py#L9)

## Uses

- [Python file `board/src/board/server.py`](server~2epy.md) · exact · 2 relations of parts inside · [`board/src/board/space/accounts.py:4`](../../../../../../board/src/board/space/accounts.py#L4)
- [Python file `board/src/board/store.py`](store~2epy.md) · exact · 1 relation of a part inside · [`board/src/board/space/accounts.py:3`](../../../../../../board/src/board/space/accounts.py#L3)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Addresses to check

- `accounts.py`: `/welcome`
- `app.py`: `/welcome`

## Neighbours

```mermaid
flowchart TB
  python_app__board__src__board__server_T2epy["Python file server.py"]
  python_app__board__src__board__store_T2epy["Python file store.py"]
  python_app__board__src__board__space["folder space"]:::this
  python_app__board__src__board__space --> python_app__board__src__board__server_T2epy
  python_app__board__src__board__space --> python_app__board__src__board__store_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  python_app__board__src__board__server_T2epy["Python file server.py"]:::outside
  python_app__board__src__board__store_T2epy["Python file store.py"]:::outside
  subgraph python_app__board__src__board__space ["folder space"]
    python_app__board__src__board__space__accounts_T2epy["Python file accounts.py"]
    python_app__board__src__board__space__app_T2epy["Python file app.py"]
  end
  python_app__board__src__board__space__accounts_T2epy --> python_app__board__src__board__server_T2epy
  python_app__board__src__board__space__accounts_T2epy --> python_app__board__src__board__store_T2epy
  python_app__board__src__board__space__app_T2epy --> python_app__board__src__board__server_T2epy
  python_app__board__src__board__space__app_T2epy --> python_app__board__src__board__space__accounts_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `board/src/board/space/app.py`](space/app~2epy.md) · No description yet. · uses 2, used by 0

### Row 2

- [Python file `board/src/board/space/accounts.py`](space/accounts~2epy.md) · No description yet. · uses 2, used by 1
