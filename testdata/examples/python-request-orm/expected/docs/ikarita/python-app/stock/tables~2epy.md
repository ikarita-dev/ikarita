---
type: Part
title: "database models stock/tables.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `stock`](../stock.md) › database models `stock/tables.py`

# database models `stock/tables.py`

- Kind: database models
- Code: [`stock/tables.py`](../../../../stock/tables.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · package `sqlmodel` · [`stock/tables.py:1`](../../../../stock/tables.py#L1)

## Used by

- [Python file `stock/main.py`](main~2epy.md) · exact · import · [`stock/main.py:6`](../../../../stock/main.py#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__stock__main_T2epy["Python file main.py"]
  python_app__stock__tables_T2epy["database models tables.py"]:::this
  python_app__stock__main_T2epy --> python_app__stock__tables_T2epy
  python_app__stock__tables_T2epy --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
