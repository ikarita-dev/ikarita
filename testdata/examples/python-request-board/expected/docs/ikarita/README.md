---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. This list can miss an address. The map does not follow a call through the middleware of an app, a method of an object whose type the code does not say, or a function that a library calls. In `reports`, the tables of SQLModel are not read yet.

## What the map did not look for

- SQL with a table name that is not a fixed text
  - [`reports/sales.py:11`](../../reports/sales.py#L11)
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- routes that a package adds
  - [`reports/main.py:19`](../../reports/main.py#L19)
- routes whose path is not a fixed text
  - [`reports/sales.py:5`](../../reports/sales.py#L5)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts

## Descriptions

17 of 17 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [FastAPI app `board`](python-app/board.md) · [`board/pyproject.toml`](../../board/pyproject.toml)
- [FastAPI app `reports`](python-app/reports.md) · [`reports/requirements.txt`](../../reports/requirements.txt)
- [Python file `board/src/board/db.py`](python-app/board/src/board/db~2epy.md) · [`board/src/board/db.py`](../../board/src/board/db.py)
- [Python file `board/src/board/deps.py`](python-app/board/src/board/deps~2epy.md) · [`board/src/board/deps.py`](../../board/src/board/deps.py)
- [Python file `board/src/board/main.py`](python-app/board/src/board/main~2epy.md) · [`board/src/board/main.py`](../../board/src/board/main.py)
- [FastAPI router `board/src/board/routes/help_pages.py`](python-app/board/src/board/routes/help_pages~2epy.md) · [`board/src/board/routes/help_pages.py`](../../board/src/board/routes/help_pages.py)
- [Python file `board/src/board/server.py`](python-app/board/src/board/server~2epy.md) · [`board/src/board/server.py`](../../board/src/board/server.py)
- [Python file `board/src/board/space/accounts.py`](python-app/board/src/board/space/accounts~2epy.md) · [`board/src/board/space/accounts.py`](../../board/src/board/space/accounts.py)
- [Python file `board/src/board/space/app.py`](python-app/board/src/board/space/app~2epy.md) · [`board/src/board/space/app.py`](../../board/src/board/space/app.py)
- [Python file `board/src/board/store.py`](python-app/board/src/board/store~2epy.md) · [`board/src/board/store.py`](../../board/src/board/store.py)
- [Python file `reports/main.py`](python-app/reports/main~2epy.md) · [`reports/main.py`](../../reports/main.py)
- [FastAPI router `reports/sales.py`](python-app/reports/sales~2epy.md) · [`reports/sales.py`](../../reports/sales.py)
- [database models `reports/tables.py`](python-app/reports/tables~2epy.md) · [`reports/tables.py`](../../reports/tables.py)
- [folder `board/src`](python-app/board/src.md) · [`board/src/board/db.py`](../../board/src/board/db.py)
- [folder `board/src/board`](python-app/board/src/board.md) · [`board/src/board/__init__.py`](../../board/src/board/__init__.py)
- [folder `board/src/board/routes`](python-app/board/src/board/routes.md) · [`board/src/board/routes/__init__.py`](../../board/src/board/routes/__init__.py)
- [folder `board/src/board/space`](python-app/board/src/board/space.md) · [`board/src/board/space/__init__.py`](../../board/src/board/space/__init__.py)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app__board("FastAPI app board · binary, website")
  python_app__reports("FastAPI app reports · website")
  python_app__board --> data_store__database_sqlite
  python_app__reports --> data_store__database_sqlite
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [FastAPI app `board`](python-app/board.md) · binary, website · No description yet. · uses 1, used by 0
- [FastAPI app `reports`](python-app/reports.md) · website · No description yet. · uses 1, used by 0

### Row 2

- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 2
