---
type: Part
title: "FastAPI router library/notices.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › FastAPI router `library/notices.py`

# FastAPI router `library/notices.py`

- Kind: FastAPI router
- Code: [`library/notices.py`](../../../../../library/notices.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /notices/{member}` · [`library/notices.py:11`](../../../../../library/notices.py#L11)
- REST `POST /notices/{member}/clean` · [`library/notices.py:18`](../../../../../library/notices.py#L18)

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · package `sqlalchemy` · [`library/notices.py:2`](../../../../../library/notices.py#L2)
- [Python file `library/db.py`](db~2epy.md) · exact · import · [`library/notices.py:4`](../../../../../library/notices.py#L4)
- [database models `library/models.py`](models~2epy.md) · exact · import · [`library/notices.py:5`](../../../../../library/notices.py#L5)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `library/api`](api.md) · exact · 1 relation of a part inside · [`library/api/main.py:3`](../../../../../library/api/main.py#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__db_T2epy["Python file db.py"]
  python_app___Aroot__library__models_T2epy["database models models.py"]
  python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]:::this
  python_app___Aroot__library__api["folder api"]
  python_app___Aroot__library__notices_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__notices_T2epy --> python_app___Aroot__library__db_T2epy
  python_app___Aroot__library__notices_T2epy --> python_app___Aroot__library__models_T2epy
  python_app___Aroot__library__api --> python_app___Aroot__library__notices_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
