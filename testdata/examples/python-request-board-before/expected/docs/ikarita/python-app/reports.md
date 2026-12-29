---
type: Part
title: "FastAPI app reports"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `reports`

# FastAPI app `reports`

- Kind: FastAPI app
- Output: website
- Code: [`reports/requirements.txt`](../../../reports/requirements.txt)
- Tags: `fastapi`, `sqlmodel`

## What it does

No description yet.

## Entry points and pages

- REST `GET /totals` · [Python file `reports/main.py`](reports/main~2epy.md) · [`reports/main.py:23`](../../../reports/main.py#L23)
- REST `GET /…/sales/{year}` · [FastAPI router `reports/sales.py`](reports/sales~2epy.md) · [`reports/sales.py:9`](../../../reports/sales.py#L9)

## Uses

- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `sqlmodel`, and 2 relations of parts inside · [`reports/requirements.txt:2`](../../../reports/requirements.txt#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app__reports("FastAPI app reports · website"):::this
  python_app__reports --> data_store__database_sqlite
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app__reports ["FastAPI app reports · website"]
    python_app__reports__main_T2epy["Python file main.py"]
    python_app__reports__sales_T2epy["FastAPI router sales.py"]
    python_app__reports__tables_T2epy["database models tables.py"]
  end
  python_app__reports__main_T2epy --> data_store__database_sqlite
  python_app__reports__main_T2epy --> python_app__reports__sales_T2epy
  python_app__reports__main_T2epy --> python_app__reports__tables_T2epy
  python_app__reports__sales_T2epy --> python_app__reports__tables_T2epy
  python_app__reports__tables_T2epy --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `reports/main.py`](reports/main~2epy.md) · No description yet. · uses 3, used by 0

### Row 2

- [FastAPI router `reports/sales.py`](reports/sales~2epy.md) · No description yet. · uses 1, used by 1
- [database models `reports/tables.py`](reports/tables~2epy.md) · No description yet. · uses 1, used by 2
