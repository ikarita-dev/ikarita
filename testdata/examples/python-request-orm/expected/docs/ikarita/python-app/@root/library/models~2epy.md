---
type: Part
title: "database models library/models.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › database models `library/models.py`

# database models `library/models.py`

- Kind: database models
- Code: [`library/models.py`](../../../../../library/models.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · package `sqlalchemy` · [`library/models.py:3`](../../../../../library/models.py#L3)
- [database models `library/base.py`](base~2epy.md) · exact · import · [`library/models.py:6`](../../../../../library/models.py#L6)

## Used by

- [FastAPI router `library/notices.py`](notices~2epy.md) · exact · import · [`library/notices.py:5`](../../../../../library/notices.py#L5)
- [FastAPI router `library/routes.py`](routes~2epy.md) · exact · import · [`library/routes.py:10`](../../../../../library/routes.py#L10)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/members/{key}`, `/tools`, `/tools/{key}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__base_T2epy["database models base.py"]
  python_app___Aroot__library__models_T2epy["database models models.py"]:::this
  python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]
  python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]
  python_app___Aroot__library__models_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__models_T2epy --> python_app___Aroot__library__base_T2epy
  python_app___Aroot__library__notices_T2epy --> python_app___Aroot__library__models_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
