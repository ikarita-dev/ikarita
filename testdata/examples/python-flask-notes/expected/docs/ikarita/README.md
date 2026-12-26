---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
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
- tests, examples, benchmarks and build scripts
- the database engine that the environment chooses: the map shows the default of the configuration
  - [`config.py:7`](../../config.py#L7)
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

5 of 10 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Flask blueprint `app/main/__init__.py`](python-app/@root/app/main/__init__~2epy.md) · [`app/main/__init__.py`](../../app/main/__init__.py)
- [Python file `app/main/routes.py`](python-app/@root/app/main/routes~2epy.md) · [`app/main/routes.py`](../../app/main/routes.py)
- [Python file `config.py`](python-app/@root/config~2epy.md) · [`config.py`](../../config.py)
- [Python file `notes.py`](python-app/@root/notes~2epy.md) · [`notes.py`](../../notes.py)
- [folder `app/main`](python-app/@root/app/main.md) · [`app/main/__init__.py`](../../app/main/__init__.py)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app___Aroot("Flask app . · website")
  python_app___Aroot --> data_store__database_redis
  python_app___Aroot --> data_store__database_sqlite
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Flask app `.`](python-app/@root.md) · website · A small app for notes. · uses 2, used by 0

### Row 2

- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1
- [SQLite database `SQLite`](data-store/database-sqlite.md) · SQLite database. · uses 0, used by 1
