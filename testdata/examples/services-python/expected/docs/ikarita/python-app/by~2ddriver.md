---
type: Part
title: "Python program by-driver"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python program `by-driver`

# Python program `by-driver`

- Kind: Python program
- Code: [`by-driver/requirements.txt`](../../../by-driver/requirements.txt)
- Tags: `sqlalchemy`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `sqlalchemy`, package `asyncpg`, and 1 relation of a part inside · [`by-driver/requirements.txt:1`](../../../by-driver/requirements.txt#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  python_app__by_T2ddriver("Python program by-driver"):::this
  python_app__by_T2ddriver --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph python_app__by_T2ddriver ["Python program by-driver"]
    python_app__by_T2ddriver__db_T2epy["Python file db.py"]
  end
  python_app__by_T2ddriver__db_T2epy --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `by-driver/db.py`](by~2ddriver/db~2epy.md) · No description yet. · uses 1, used by 0
