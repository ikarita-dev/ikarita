---
type: Part
title: "folder board/src/board"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `board`](../../board.md) › [folder `board/src`](../src.md) › folder `board/src/board`

# folder `board/src/board`

- Kind: folder
- Code: [`board/src/board/__init__.py`](../../../../../board/src/board/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /v1/notes/{note}` · [Python file `board/src/board/server.py`](board/server~2epy.md) · [`board/src/board/server.py:39`](../../../../../board/src/board/server.py#L39)
- REST `GET /v1/health` · [Python file `board/src/board/server.py`](board/server~2epy.md) · [`board/src/board/server.py:25`](../../../../../board/src/board/server.py#L25)
- REST `GET /v1/help/words` · [FastAPI router `board/src/board/routes/help_pages.py`](board/routes/help_pages~2epy.md) · [`board/src/board/routes/help_pages.py:9`](../../../../../board/src/board/routes/help_pages.py#L9)
- REST `GET /v1/notes` · [Python file `board/src/board/server.py`](board/server~2epy.md) · [`board/src/board/server.py:30`](../../../../../board/src/board/server.py#L30)
- REST `GET /v1/search` · [Python file `board/src/board/server.py`](board/server~2epy.md) · [`board/src/board/server.py:44`](../../../../../board/src/board/server.py#L44)
- REST `GET /welcome` · [Python file `board/src/board/space/accounts.py`](board/space/accounts~2epy.md) · [`board/src/board/space/accounts.py:9`](../../../../../board/src/board/space/accounts.py#L9)
- REST `POST /v1/notes` · [Python file `board/src/board/server.py`](board/server~2epy.md) · [`board/src/board/server.py:34`](../../../../../board/src/board/server.py#L34)
- CLI `board` · [Python file `board/src/board/main.py`](board/main~2epy.md) · [`board/src/board/main.py:6`](../../../../../board/src/board/main.py#L6)

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`board/src/board/db.py:1`](../../../../../board/src/board/db.py#L1)

## Used by

None.

## Addresses to check

- `db.py`: `/v1/health`, `/v1/notes`, `/v1/notes/{note}`, `/v1/search`, `/welcome`
- `deps.py`: `/v1/help/words`, `/v1/notes`, `/v1/notes/{note}`
- `server.py`: `/v1/health`, `/v1/help/words`, `/v1/notes`, `/v1/notes/{note}`, `/v1/search`
- `store.py`: `/v1/notes`, `/v1/notes/{note}`, `/v1/search`, `/welcome`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__board__src__board["folder board"]:::this
  python_app__board__src__board --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 7 parts inside, 1 related part outside and 9 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app__board__src__board ["folder board"]
    python_app__board__src__board__db_T2epy["Python file db.py"]
    python_app__board__src__board__deps_T2epy["Python file deps.py"]
    python_app__board__src__board__main_T2epy["Python file main.py"]
    python_app__board__src__board__server_T2epy["Python file server.py"]
    python_app__board__src__board__store_T2epy["Python file store.py"]
    python_app__board__src__board__routes["folder routes"]
    python_app__board__src__board__space["folder space"]
  end
  python_app__board__src__board__db_T2epy --> data_store__database_sqlite
  python_app__board__src__board__main_T2epy --> python_app__board__src__board__server_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__db_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__deps_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__store_T2epy
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__routes
  python_app__board__src__board__routes --> python_app__board__src__board__deps_T2epy
  python_app__board__src__board__space --> python_app__board__src__board__server_T2epy
  python_app__board__src__board__space --> python_app__board__src__board__store_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `board/src/board/main.py`](board/main~2epy.md) · No description yet. · uses 1, used by 0
- [folder `board/src/board/space`](board/space.md) · No description yet. · uses 2, used by 0

### Row 2

- [Python file `board/src/board/server.py`](board/server~2epy.md) · No description yet. · uses 4, used by 2

### Row 3

- [Python file `board/src/board/db.py`](board/db~2epy.md) · No description yet. · uses 1, used by 1
- [Python file `board/src/board/deps.py`](board/deps~2epy.md) · No description yet. · uses 0, used by 2
- [Python file `board/src/board/store.py`](board/store~2epy.md) · No description yet. · uses 0, used by 2
- [folder `board/src/board/routes`](board/routes.md) · No description yet. · uses 1, used by 1
