---
type: Part
title: "Python program by-example"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python program `by-example`

# Python program `by-example`

- Kind: Python program
- Code: [`by-example/requirements.txt`](../../../by-example/requirements.txt)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `peewee`, and 1 relation of a part inside · [`by-example/requirements.txt:1`](../../../by-example/requirements.txt#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  python_app__by_T2dexample("Python program by-example"):::this
  python_app__by_T2dexample --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph python_app__by_T2dexample ["Python program by-example"]
    python_app__by_T2dexample__db_T2epy["Python file db.py"]
  end
  python_app__by_T2dexample__db_T2epy --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `by-example/db.py`](by~2dexample/db~2epy.md) · No description yet. · uses 1, used by 0
