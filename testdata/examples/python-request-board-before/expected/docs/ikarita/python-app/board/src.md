---
type: Part
title: "folder board/src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `board`](../board.md) › folder `board/src`

# folder `board/src`

- Kind: folder
- Code: [`board/src/board/db.py`](../../../../board/src/board/db.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /v1/notes/{note}` · [Python file `board/src/board/server.py`](src/board/server~2epy.md) · [`board/src/board/server.py:39`](../../../../board/src/board/server.py#L39)
- REST `GET /v1/health` · [Python file `board/src/board/server.py`](src/board/server~2epy.md) · [`board/src/board/server.py:25`](../../../../board/src/board/server.py#L25)
- REST `GET /v1/help/words` · [FastAPI router `board/src/board/routes/help_pages.py`](src/board/routes/help_pages~2epy.md) · [`board/src/board/routes/help_pages.py:9`](../../../../board/src/board/routes/help_pages.py#L9)
- REST `GET /v1/notes` · [Python file `board/src/board/server.py`](src/board/server~2epy.md) · [`board/src/board/server.py:30`](../../../../board/src/board/server.py#L30)
- REST `GET /v1/search` · [Python file `board/src/board/server.py`](src/board/server~2epy.md) · [`board/src/board/server.py:44`](../../../../board/src/board/server.py#L44)
- REST `GET /welcome` · [Python file `board/src/board/space/accounts.py`](src/board/space/accounts~2epy.md) · [`board/src/board/space/accounts.py:9`](../../../../board/src/board/space/accounts.py#L9)
- REST `POST /v1/notes` · [Python file `board/src/board/server.py`](src/board/server~2epy.md) · [`board/src/board/server.py:34`](../../../../board/src/board/server.py#L34)
- CLI `board` · [Python file `board/src/board/main.py`](src/board/main~2epy.md) · [`board/src/board/main.py:6`](../../../../board/src/board/main.py#L6)

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`board/src/board/db.py:1`](../../../../board/src/board/db.py#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__board__src["folder src"]:::this
  python_app__board__src --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app__board__src ["folder src"]
    python_app__board__src__board["folder board"]
  end
  python_app__board__src__board --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `board/src/board`](src/board.md) · No description yet. · uses 1, used by 0
