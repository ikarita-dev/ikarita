---
type: Part
title: "Python file backend/app/core/db.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `backend`](../../../backend.md) › [folder `backend/app`](../../app.md) › [folder `backend/app/core`](../core.md) › Python file `backend/app/core/db.py`

# Python file `backend/app/core/db.py`

- Kind: Python file
- Code: [`backend/app/core/db.py`](../../../../../../backend/app/core/db.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `sqlmodel` · [`backend/app/core/db.py:1`](../../../../../../backend/app/core/db.py#L1)
- [Python file `backend/app/core/config.py`](config~2epy.md) · exact · import · [`backend/app/core/db.py:3`](../../../../../../backend/app/core/db.py#L3)

## Used by

- [folder `backend/app/api`](../api.md) · exact · 1 relation of a part inside · [`backend/app/api/routes/tickets.py:6`](../../../../../../backend/app/api/routes/tickets.py#L6)

## Addresses to check

- `/api/v1/tickets/{ticket_id}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app__backend__app__core__config_T2epy["Python file config.py"]
  python_app__backend__app__core__db_T2epy["Python file db.py"]:::this
  python_app__backend__app__api["folder api"]:::outside
  python_app__backend__app__core__db_T2epy --> data_store__database_postgresql
  python_app__backend__app__core__db_T2epy --> python_app__backend__app__core__config_T2epy
  python_app__backend__app__api --> python_app__backend__app__core__db_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
