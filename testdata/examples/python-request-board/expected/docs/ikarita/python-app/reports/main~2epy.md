---
type: Part
title: "Python file reports/main.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `reports`](../reports.md) › Python file `reports/main.py`

# Python file `reports/main.py`

- Kind: Python file
- Code: [`reports/main.py`](../../../../reports/main.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /totals` · [`reports/main.py:23`](../../../../reports/main.py#L23)

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · package `sqlmodel` · [`reports/main.py:4`](../../../../reports/main.py#L4)
- [FastAPI router `reports/sales.py`](sales~2epy.md) · exact · import · [`reports/main.py:6`](../../../../reports/main.py#L6)
- [database models `reports/tables.py`](tables~2epy.md) · exact · import · [`reports/main.py:7`](../../../../reports/main.py#L7)

## Used by

None.

## Addresses to check

- `/totals`, `/…/sales/{year}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__reports__main_T2epy["Python file main.py"]:::this
  python_app__reports__sales_T2epy["FastAPI router sales.py"]
  python_app__reports__tables_T2epy["database models tables.py"]
  python_app__reports__main_T2epy --> data_store__database_sqlite
  python_app__reports__main_T2epy --> python_app__reports__sales_T2epy
  python_app__reports__main_T2epy --> python_app__reports__tables_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
