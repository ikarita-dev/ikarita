---
type: Part
title: "folder backend/app/core"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `backend`](../../backend.md) › [folder `backend/app`](../app.md) › folder `backend/app/core`

# folder `backend/app/core`

- Kind: folder
- Code: [`backend/app/core/config.py`](../../../../../backend/app/core/config.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`backend/app/core/db.py:1`](../../../../../backend/app/core/db.py#L1)

## Used by

- [Python file `backend/app/main.py`](main~2epy.md) · exact · 1 relation of a part inside · [`backend/app/main.py:7`](../../../../../backend/app/main.py#L7)
- [folder `backend/app/api`](api.md) · exact · 1 relation of a part inside · [`backend/app/api/routes/tickets.py:6`](../../../../../backend/app/api/routes/tickets.py#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app__backend__app__main_T2epy["Python file main.py"]
  python_app__backend__app__api["folder api"]
  python_app__backend__app__core["folder core"]:::this
  python_app__backend__app__main_T2epy --> python_app__backend__app__core
  python_app__backend__app__api --> python_app__backend__app__core
  python_app__backend__app__core --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app__backend__app__main_T2epy["Python file main.py"]:::outside
  python_app__backend__app__api["folder api"]:::outside
  subgraph python_app__backend__app__core ["folder core"]
    python_app__backend__app__core__config_T2epy["Python file config.py"]
    python_app__backend__app__core__db_T2epy["Python file db.py"]
  end
  python_app__backend__app__core__db_T2epy --> data_store__database_postgresql
  python_app__backend__app__core__db_T2epy --> python_app__backend__app__core__config_T2epy
  python_app__backend__app__main_T2epy --> python_app__backend__app__core__config_T2epy
  python_app__backend__app__api --> python_app__backend__app__core__db_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `backend/app/core/db.py`](core/db~2epy.md) · No description yet. · uses 2, used by 1

### Row 2

- [Python file `backend/app/core/config.py`](core/config~2epy.md) · The settings of the desk, from the environment. · uses 0, used by 2
