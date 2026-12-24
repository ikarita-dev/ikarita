---
type: Part
title: "Python file by-driver/db.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python program `by-driver`](../by~2ddriver.md) › Python file `by-driver/db.py`

# Python file `by-driver/db.py`

- Kind: Python file
- Code: [`by-driver/db.py`](../../../../by-driver/db.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlalchemy` · [`by-driver/db.py:3`](../../../../by-driver/db.py#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app__by_T2ddriver__db_T2epy["Python file db.py"]:::this
  python_app__by_T2ddriver__db_T2epy --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
