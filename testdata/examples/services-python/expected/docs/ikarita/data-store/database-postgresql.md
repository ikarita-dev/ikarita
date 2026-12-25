---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`by-driver/requirements.txt:2`](../../../by-driver/requirements.txt#L2)

## Used for

- [Python program `no-engine`](../python-app/no~2dengine.md): No description yet. Package `psycopg`.

`by-driver ›`

- [Python file `by-driver/db.py`](../python-app/by~2ddriver/db~2epy.md): No description yet. Package `sqlalchemy`.

`by-example ›`

- [Python file `by-example/db.py`](../python-app/by~2dexample/db~2epy.md): No description yet. Package `peewee`.

## What it does

- Package: `asyncpg in by-driver/requirements.txt`
- Package: `peewee in by-example/requirements.txt`
- Package: `psycopg in no-engine/requirements.txt`
- Package: `sqlalchemy in by-driver/requirements.txt`
- engine set in: [`by-driver/requirements.txt`](../../../by-driver/requirements.txt)
- engine by default (the environment can change it): [`by-example/.env.example:2`](../../../by-example/.env.example#L2)
- Variable that these files read: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Python program `by-driver`](../python-app/by~2ddriver.md) · exact · package `sqlalchemy`, package `asyncpg`, and 1 relation of a part inside · [`by-driver/requirements.txt:1`](../../../by-driver/requirements.txt#L1)
- [Python program `by-example`](../python-app/by~2dexample.md) · exact · package `peewee`, and 1 relation of a part inside · [`by-example/requirements.txt:1`](../../../by-example/requirements.txt#L1)
- [Python program `no-engine`](../python-app/no~2dengine.md) · exact · package `psycopg` · [`no-engine/requirements.txt:2`](../../../no-engine/requirements.txt#L2)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  python_app__by_T2ddriver("Python program by-driver")
  python_app__by_T2dexample("Python program by-example")
  python_app__no_T2dengine("Python program no-engine")
  python_app__by_T2ddriver --> data_store__database_postgresql
  python_app__by_T2dexample --> data_store__database_postgresql
  python_app__no_T2dengine --> data_store__database_postgresql
  classDef this stroke-width:3px
```
