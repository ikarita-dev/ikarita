---
type: Part
title: "folder board/src/board/routes"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `board`](../../../board.md) › [folder `board/src`](../../src.md) › [folder `board/src/board`](../board.md) › folder `board/src/board/routes`

# folder `board/src/board/routes`

- Kind: folder
- Code: [`board/src/board/routes/__init__.py`](../../../../../../board/src/board/routes/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /v1/help/words` · [FastAPI router `board/src/board/routes/help_pages.py`](routes/help_pages~2epy.md) · [`board/src/board/routes/help_pages.py:9`](../../../../../../board/src/board/routes/help_pages.py#L9)

## Uses

- [Python file `board/src/board/deps.py`](deps~2epy.md) · exact · 1 relation of a part inside · [`board/src/board/routes/help_pages.py:3`](../../../../../../board/src/board/routes/help_pages.py#L3)

## Used by

- [Python file `board/src/board/server.py`](server~2epy.md) · exact · 1 relation of a part inside · [`board/src/board/server.py:6`](../../../../../../board/src/board/server.py#L6)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `help_pages.py`: `/v1/help/words`

## Neighbours

```mermaid
flowchart TB
  python_app__board__src__board__deps_T2epy["Python file deps.py"]
  python_app__board__src__board__server_T2epy["Python file server.py"]
  python_app__board__src__board__routes["folder routes"]:::this
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__routes
  python_app__board__src__board__routes --> python_app__board__src__board__deps_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  python_app__board__src__board__deps_T2epy["Python file deps.py"]:::outside
  python_app__board__src__board__server_T2epy["Python file server.py"]:::outside
  subgraph python_app__board__src__board__routes ["folder routes"]
    python_app__board__src__board__routes__help_Upages_T2epy["FastAPI router help_pages.py"]
  end
  python_app__board__src__board__routes__help_Upages_T2epy --> python_app__board__src__board__deps_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__routes__help_Upages_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [FastAPI router `board/src/board/routes/help_pages.py`](routes/help_pages~2epy.md) · No description yet. · uses 1, used by 1
