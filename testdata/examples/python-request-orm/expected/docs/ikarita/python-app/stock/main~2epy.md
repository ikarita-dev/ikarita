---
type: Part
title: "Python file stock/main.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `stock`](../stock.md) › Python file `stock/main.py`

# Python file `stock/main.py`

- Kind: Python file
- Code: [`stock/main.py`](../../../../stock/main.py)

## What it does

No description yet.

## Entry points and pages

- REST `GET /boxes/{key}/parts` · [`stock/main.py:41`](../../../../stock/main.py#L41)
- REST `POST /parts` · [`stock/main.py:25`](../../../../stock/main.py#L25)
- REST `PUT /parts/{name}` · [`stock/main.py:34`](../../../../stock/main.py#L34)

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · package `sqlmodel` · [`stock/main.py:4`](../../../../stock/main.py#L4)
- [database models `stock/tables.py`](tables~2epy.md) · exact · import · [`stock/main.py:6`](../../../../stock/main.py#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__stock__main_T2epy["Python file main.py"]:::this
  python_app__stock__tables_T2epy["database models tables.py"]
  python_app__stock__main_T2epy --> data_store__database_sqlite
  python_app__stock__main_T2epy --> python_app__stock__tables_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
