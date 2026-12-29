---
type: Part
title: "database models reports/tables.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `reports`](../reports.md) › database models `reports/tables.py`

# database models `reports/tables.py`

- Kind: database models
- Code: [`reports/tables.py`](../../../../reports/tables.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · package `sqlmodel` · [`reports/tables.py:1`](../../../../reports/tables.py#L1)

## Used by

- [Python file `reports/main.py`](main~2epy.md) · exact · import · [`reports/main.py:7`](../../../../reports/main.py#L7)
- [FastAPI router `reports/sales.py`](sales~2epy.md) · exact · import · [`reports/sales.py:3`](../../../../reports/sales.py#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__reports__main_T2epy["Python file main.py"]
  python_app__reports__sales_T2epy["FastAPI router sales.py"]
  python_app__reports__tables_T2epy["database models tables.py"]:::this
  python_app__reports__main_T2epy --> python_app__reports__tables_T2epy
  python_app__reports__sales_T2epy --> python_app__reports__tables_T2epy
  python_app__reports__tables_T2epy --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
