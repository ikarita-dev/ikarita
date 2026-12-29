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

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. This list can miss an address. The map does not follow a call through the middleware of an app, a method of an object whose type the code does not say, or a function that a library calls.

## What the map did not look for

- SQL with a table name that is not a fixed text
  - [`library/store.py:11`](../../library/store.py#L11)
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts

## Descriptions

14 of 17 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [FastAPI app `library`](python-app/@root.md) · [`pyproject.toml`](../../pyproject.toml)
- [FastAPI app `stock`](python-app/stock.md) · [`stock/pyproject.toml`](../../stock/pyproject.toml)
- [FastAPI router `library/api/main.py`](python-app/@root/library/api/main~2epy.md) · [`library/api/main.py`](../../library/api/main.py)
- [database models `library/base.py`](python-app/@root/library/base~2epy.md) · [`library/base.py`](../../library/base.py)
- [Python file `library/db.py`](python-app/@root/library/db~2epy.md) · [`library/db.py`](../../library/db.py)
- [Python file `library/main.py`](python-app/@root/library/main~2epy.md) · [`library/main.py`](../../library/main.py)
- [database models `library/models.py`](python-app/@root/library/models~2epy.md) · [`library/models.py`](../../library/models.py)
- [FastAPI router `library/notices.py`](python-app/@root/library/notices~2epy.md) · [`library/notices.py`](../../library/notices.py)
- [FastAPI router `library/routes.py`](python-app/@root/library/routes~2epy.md) · [`library/routes.py`](../../library/routes.py)
- [Python file `stock/main.py`](python-app/stock/main~2epy.md) · [`stock/main.py`](../../stock/main.py)
- [database models `stock/tables.py`](python-app/stock/tables~2epy.md) · [`stock/tables.py`](../../stock/tables.py)
- [folder `library`](python-app/@root/library.md) · [`library/__init__.py`](../../library/__init__.py)
- [folder `library/api`](python-app/@root/library/api.md) · [`library/api/__init__.py`](../../library/api/__init__.py)
- [folder `library/old`](python-app/@root/library/old.md) · [`library/old/__init__.py`](../../library/old/__init__.py)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app___Aroot("FastAPI app library · binary, website")
  python_app__stock("FastAPI app stock · website")
  python_app___Aroot --> data_store__database_sqlite
  python_app__stock --> data_store__database_sqlite
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [FastAPI app `library`](python-app/@root.md) · binary, website · No description yet. · uses 1, used by 0
- [FastAPI app `stock`](python-app/stock.md) · website · No description yet. · uses 1, used by 0

### Row 2

- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 2
