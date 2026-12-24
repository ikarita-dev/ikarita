---
type: Part
title: "database models backend/app/models.py"
description: "The tables of the desk: agents and tickets."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `backend`](../../backend.md) › [folder `backend/app`](../app.md) › database models `backend/app/models.py`

# database models `backend/app/models.py`

- Kind: database models
- Code: [`backend/app/models.py`](../../../../../backend/app/models.py)

## What it does

> The tables of the desk: agents and tickets.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `sqlmodel` · [`backend/app/models.py:3`](../../../../../backend/app/models.py#L3)

## Used by

- [Python file `backend/app/crud.py`](crud~2epy.md) · exact · import · [`backend/app/crud.py:1`](../../../../../backend/app/crud.py#L1)
- [folder `backend/app/api`](api.md) · exact · 2 relations of parts inside · [`backend/app/api/routes/agents.py:3`](../../../../../backend/app/api/routes/agents.py#L3)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app__backend__app__crud_T2epy["Python file crud.py"]
  python_app__backend__app__models_T2epy["database models models.py"]:::this
  python_app__backend__app__api["folder api"]
  python_app__backend__app__crud_T2epy --> python_app__backend__app__models_T2epy
  python_app__backend__app__models_T2epy --> data_store__database_postgresql
  python_app__backend__app__api --> python_app__backend__app__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
