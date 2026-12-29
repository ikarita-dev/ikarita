---
type: Part
title: "database models library/old/models.py"
description: "The members of the paper cards: the same class name, another table."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `library`](../../../@root.md) › [folder `library`](../../library.md) › [folder `library/old`](../old.md) › database models `library/old/models.py`

# database models `library/old/models.py`

- Kind: database models
- Code: [`library/old/models.py`](../../../../../../library/old/models.py)

## What it does

> The members of the paper cards: the same class name, another table.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../../data-store/database-sqlite.md) · exact · package `sqlalchemy` · [`library/old/models.py:1`](../../../../../../library/old/models.py#L1)
- [database models `library/base.py`](../base~2epy.md) · exact · import · [`library/old/models.py:3`](../../../../../../library/old/models.py#L3)

## Used by

- [FastAPI router `library/routes.py`](../routes~2epy.md) · exact · import · [`library/routes.py:11`](../../../../../../library/routes.py#L11)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__base_T2epy["database models base.py"]:::outside
  python_app___Aroot__library__old__models_T2epy["database models models.py"]:::this
  python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]:::outside
  python_app___Aroot__library__old__models_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__old__models_T2epy --> python_app___Aroot__library__base_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__old__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
