---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`backend/pyproject.toml:3`](../../../backend/pyproject.toml#L3)

## Used for

`backend › app ›`

- [database models `backend/app/models.py`](../python-app/backend/app/models~2epy.md): The tables of the desk: agents and tickets. Package `sqlmodel`.

`backend › app › core ›`

- [Python file `backend/app/core/db.py`](../python-app/backend/app/core/db~2epy.md): No description yet. Package `sqlmodel`.

## What it does

- Package: `psycopg in backend/pyproject.toml`
- Package: `sqlmodel in backend/pyproject.toml`
- engine set in: [`backend/app/core/config.py:11`](../../../backend/app/core/config.py#L11)
- Variable with its name: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [FastAPI app `backend`](../python-app/backend.md) · exact · package `psycopg`, package `sqlmodel`, and 2 relations of parts inside · [`backend/pyproject.toml:3`](../../../backend/pyproject.toml#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  python_app__backend("FastAPI app backend · website")
  python_app__backend --> data_store__database_postgresql
  classDef this stroke-width:3px
```
