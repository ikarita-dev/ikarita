---
type: Part
title: "Python program no-engine"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python program `no-engine`

# Python program `no-engine`

- Kind: Python program
- Code: [`no-engine/requirements.txt`](../../../no-engine/requirements.txt)
- Tags: `sqlalchemy`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · package `mysqlclient` · [`no-engine/requirements.txt:3`](../../../no-engine/requirements.txt#L3)
- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `psycopg` · [`no-engine/requirements.txt:2`](../../../no-engine/requirements.txt#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  python_app__no_T2dengine("Python program no-engine"):::this
  python_app__no_T2dengine --> data_store__database_mysql
  python_app__no_T2dengine --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph python_app__no_T2dengine ["Python program no-engine"]
    python_app__no_T2dengine__db_T2epy["Python file db.py"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `no-engine/db.py`](no~2dengine/db~2epy.md) · No description yet. · uses 0, used by 0
