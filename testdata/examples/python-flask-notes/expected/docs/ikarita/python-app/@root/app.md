---
type: Part
title: "folder app"
description: "A small app for notes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Flask app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/__init__.py`](../../../../app/__init__.py)

## What it does

> A small app for notes.
>
> Use it with::
>
>     app = Flask(__name__)

## Entry points and pages

- REST `GET /` · [Python file `app/main/routes.py`](app/main/routes~2epy.md) · [`app/main/routes.py:9`](../../../../app/main/routes.py#L9)
- Page `index.html` · [Python file `app/main/routes.py`](app/main/routes~2epy.md) · [`app/templates/index.html`](../../../../app/templates/index.html)

## Uses

- [Redis database `Redis`](../../data-store/database-redis.md) · exact · 1 relation of a part inside · [`app/cache.py:3`](../../../../app/cache.py#L3)
- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`app/__init__.py:9`](../../../../app/__init__.py#L9)
- [Python file `config.py`](config~2epy.md) · exact · 1 relation of a part inside · [`app/__init__.py:11`](../../../../app/__init__.py#L11)

## Used by

- [Python file `notes.py`](notes~2epy.md) · exact · 2 relations of parts inside · [`notes.py:1`](../../../../notes.py#L1)

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__config_T2epy["Python file config.py"]
  python_app___Aroot__notes_T2epy["Python file notes.py"]
  python_app___Aroot__app["folder app"]:::this
  python_app___Aroot__notes_T2epy --> python_app___Aroot__app
  python_app___Aroot__app --> data_store__database_redis
  python_app___Aroot__app --> data_store__database_sqlite
  python_app___Aroot__app --> python_app___Aroot__config_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 4 related parts outside and 9 relations.

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__config_T2epy["Python file config.py"]:::outside
  python_app___Aroot__notes_T2epy["Python file notes.py"]:::outside
  subgraph python_app___Aroot__app ["folder app"]
    python_app___Aroot__app___U_Uinit_U_U_T2epy["Python file __init__.py"]
    python_app___Aroot__app__cache_T2epy["Python file cache.py"]
    python_app___Aroot__app__models_T2epy["database models models.py"]
    python_app___Aroot__app__main["folder main"]
    python_app___Aroot__app__static["static folder static"]
  end
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> data_store__database_sqlite
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> python_app___Aroot__config_T2epy
  python_app___Aroot__app___U_Uinit_U_U_T2epy --> python_app___Aroot__app__main
  python_app___Aroot__app__cache_T2epy --> data_store__database_redis
  python_app___Aroot__app__models_T2epy --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__notes_T2epy --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__notes_T2epy --> python_app___Aroot__app__models_T2epy
  python_app___Aroot__app__main --> python_app___Aroot__app___U_Uinit_U_U_T2epy
  python_app___Aroot__app__main --> python_app___Aroot__app__models_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `app/__init__.py`](app/__init__~2epy.md) · A small app for notes. · uses 3, used by 3
- [Python file `app/cache.py`](app/cache~2epy.md) · Keeps the last notes in memory. · uses 1, used by 0
- [static folder `app/static`](app/static.md) · Static folder: files `1 .css`. · uses 0, used by 0

### Row 2

- [database models `app/models.py`](app/models~2epy.md) · One note of a person. · uses 1, used by 2
- [folder `app/main`](app/main.md) · No description yet. · uses 2, used by 1
