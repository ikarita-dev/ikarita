---
type: Part
title: "Python file board/src/board/db.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `board`](../../../board.md) › [folder `board/src`](../../src.md) › [folder `board/src/board`](../board.md) › Python file `board/src/board/db.py`

# Python file `board/src/board/db.py`

- Kind: Python file
- Code: [`board/src/board/db.py`](../../../../../../board/src/board/db.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../../data-store/database-sqlite.md) · exact · package `sqlite3` · [`board/src/board/db.py:1`](../../../../../../board/src/board/db.py#L1)

## Used by

- [Python file `board/src/board/server.py`](server~2epy.md) · exact · import · [`board/src/board/server.py:4`](../../../../../../board/src/board/server.py#L4)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/v1/health`, `/v1/notes`, `/v1/notes/{note}`, `/v1/search`, `/welcome`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__board__src__board__db_T2epy["Python file db.py"]:::this
  python_app__board__src__board__server_T2epy["Python file server.py"]
  python_app__board__src__board__db_T2epy --> data_store__database_sqlite
  python_app__board__src__board__server_T2epy --> python_app__board__src__board__db_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
