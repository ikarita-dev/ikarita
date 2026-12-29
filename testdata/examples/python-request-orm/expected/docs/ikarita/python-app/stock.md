---
type: Part
title: "FastAPI app stock"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `stock`

# FastAPI app `stock`

- Kind: FastAPI app
- Output: website
- Code: [`stock/pyproject.toml`](../../../stock/pyproject.toml)
- Tags: `fastapi`, `sqlmodel`

## What it does

No description yet.

## Entry points and pages

- REST `GET /boxes/{key}/parts` · [Python file `stock/main.py`](stock/main~2epy.md) · [`stock/main.py:41`](../../../stock/main.py#L41)
- REST `POST /parts` · [Python file `stock/main.py`](stock/main~2epy.md) · [`stock/main.py:25`](../../../stock/main.py#L25)
- REST `PUT /parts/{name}` · [Python file `stock/main.py`](stock/main~2epy.md) · [`stock/main.py:34`](../../../stock/main.py#L34)

## Uses

- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `sqlmodel`, and 2 relations of parts inside · [`stock/pyproject.toml:4`](../../../stock/pyproject.toml#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app__stock("FastAPI app stock · website"):::this
  python_app__stock --> data_store__database_sqlite
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  subgraph python_app__stock ["FastAPI app stock · website"]
    python_app__stock__main_T2epy["Python file main.py"]
    python_app__stock__tables_T2epy["database models tables.py"]
  end
  python_app__stock__main_T2epy --> data_store__database_sqlite
  python_app__stock__main_T2epy --> python_app__stock__tables_T2epy
  python_app__stock__tables_T2epy --> data_store__database_sqlite
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `stock/main.py`](stock/main~2epy.md) · No description yet. · uses 2, used by 0

### Row 2

- [database models `stock/tables.py`](stock/tables~2epy.md) · No description yet. · uses 1, used by 1
