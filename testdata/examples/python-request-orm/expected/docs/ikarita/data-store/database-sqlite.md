---
type: Part
title: "SQLite database SQLite"
description: "SQLite database."
x-ikarita-format: "1"
---

[Map](../README.md) › SQLite database `SQLite`

# SQLite database `SQLite`

- Kind: SQLite database
- Code: [`pyproject.toml:4`](../../../pyproject.toml#L4)

## Used for

`library › library ›`

- [database models `library/base.py`](../python-app/@root/library/base~2epy.md): No description yet. Package `sqlalchemy`.
- [Python file `library/db.py`](../python-app/@root/library/db~2epy.md): No description yet. Package `sqlalchemy`.
- [database models `library/models.py`](../python-app/@root/library/models~2epy.md): No description yet. Package `sqlalchemy`.
- [FastAPI router `library/notices.py`](../python-app/@root/library/notices~2epy.md): No description yet. Package `sqlalchemy`.
- [FastAPI router `library/routes.py`](../python-app/@root/library/routes~2epy.md): No description yet. Package `sqlalchemy`.
- [Python file `library/store.py`](../python-app/@root/library/store~2epy.md): A store of any class: the code says the class only when it runs. Package `sqlalchemy`.

`library › library › old ›`

- [database models `library/old/models.py`](../python-app/@root/library/old/models~2epy.md): The members of the paper cards: the same class name, another table. Package `sqlalchemy`.

`stock ›`

- [Python file `stock/main.py`](../python-app/stock/main~2epy.md): No description yet. Package `sqlmodel`.
- [database models `stock/tables.py`](../python-app/stock/tables~2epy.md): No description yet. Package `sqlmodel`.

## What it does

- Package: `aiosqlite in pyproject.toml`
- Package: `sqlalchemy in pyproject.toml`
- Package: `sqlmodel in stock/pyproject.toml`
- engine set in: [`library/db.py:3`](../../../library/db.py#L3)
- engine set in: [`stock/main.py:8`](../../../stock/main.py#L8)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [FastAPI app `library`](../python-app/@root.md) · exact · package `aiosqlite`, package `sqlalchemy`, and 7 relations of parts inside · [`pyproject.toml:4`](../../../pyproject.toml#L4)
- [FastAPI app `stock`](../python-app/stock.md) · exact · package `sqlmodel`, and 2 relations of parts inside · [`stock/pyproject.toml:4`](../../../stock/pyproject.toml#L4)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::this
  python_app___Aroot("FastAPI app library · binary, website")
  python_app__stock("FastAPI app stock · website")
  python_app___Aroot --> data_store__database_sqlite
  python_app__stock --> data_store__database_sqlite
  classDef this stroke-width:3px
```
