---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`reports/requirements.txt:2`](../../../reports/requirements.txt#L2)

## Used for

`board › src › board ›`

- [Python file `board/src/board/db.py`](../python-app/board/src/board/db~2epy.md): No description yet. Package `sqlite3`.

`reports ›`

- [Python file `reports/main.py`](../python-app/reports/main~2epy.md): No description yet. Package `sqlmodel`.
- [database models `reports/tables.py`](../python-app/reports/tables~2epy.md): No description yet. Package `sqlmodel`.

## What it does

- Package: `sqlite3 in board/src/board/db.py`
- Package: `sqlmodel in reports/requirements.txt`
- engine set in: [`reports/tables.py:3`](../../../reports/tables.py#L3)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [FastAPI app `board`](../python-app/board.md) · exact · 1 relation of a part inside · [`board/src/board/db.py:1`](../../../board/src/board/db.py#L1)
- [FastAPI app `reports`](../python-app/reports.md) · exact · package `sqlmodel`, and 2 relations of parts inside · [`reports/requirements.txt:2`](../../../reports/requirements.txt#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  python_app__board("FastAPI app board · binary, website")
  python_app__reports("FastAPI app reports · website")
  python_app__board --> data_store__database_sqlite
  python_app__reports --> data_store__database_sqlite
  classDef this stroke-width:3px
```
