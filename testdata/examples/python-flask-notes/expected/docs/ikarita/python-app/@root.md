---
type: Part
title: "Flask app ."
description: "A small app for notes."
x-ikarita-format: "1"
---

[Map](../README.md) › Flask app `.`

# Flask app `.`

- Kind: Flask app
- Output: website
- Code: [`requirements.txt`](../../../requirements.txt)
- Tags: `flask`

## What it does

> A small app for notes.
>
> Use it with::
>
>     app = Flask(__name__)

Not on the map: 2 scripts.

## Entry points and pages

- REST `GET /` · [Python file `app/main/routes.py`](@root/app/main/routes~2epy.md) · [`app/main/routes.py:9`](../../../app/main/routes.py#L9)
- Page `index.html` · [Python file `app/main/routes.py`](@root/app/main/routes~2epy.md) · [`app/templates/index.html`](../../../app/templates/index.html)

## Uses

- [Redis database `Redis`](../data-store/database-redis.md) · exact · package `redis`, and 1 relation of a part inside · [`requirements.txt:3`](../../../requirements.txt#L3)
- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `flask-sqlalchemy`, and 1 relation of a part inside · [`requirements.txt:2`](../../../requirements.txt#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app___Aroot("Flask app . · website"):::this
  python_app___Aroot --> data_store__database_redis
  python_app___Aroot --> data_store__database_sqlite
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app___Aroot ["Flask app . · website"]
    python_app___Aroot__config_T2epy["Python file config.py"]
    python_app___Aroot__notes_T2epy["Python file notes.py"]
    python_app___Aroot__app["folder app"]
  end
  python_app___Aroot__notes_T2epy --> python_app___Aroot__app
  python_app___Aroot__app --> data_store__database_redis
  python_app___Aroot__app --> data_store__database_sqlite
  python_app___Aroot__app --> python_app___Aroot__config_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `notes.py`](@root/notes~2epy.md) · No description yet. · uses 1, used by 0

### Row 2

- [Python file `config.py`](@root/config~2epy.md) · No description yet. · uses 0, used by 1
- [folder `app`](@root/app.md) · A small app for notes. · uses 3, used by 1
