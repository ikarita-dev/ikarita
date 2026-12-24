---
type: Part
title: "Python program by-address"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python program `by-address`

# Python program `by-address`

- Kind: Python program
- Code: [`by-address/requirements.txt`](../../../by-address/requirements.txt)
- Tags: `sqlalchemy`

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · package `sqlalchemy`, and 1 relation of a part inside · [`by-address/requirements.txt:1`](../../../by-address/requirements.txt#L1)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  python_app__by_T2daddress("Python program by-address"):::this
  python_app__by_T2daddress --> data_store__database_mysql
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  subgraph python_app__by_T2daddress ["Python program by-address"]
    python_app__by_T2daddress__db_T2epy["Python file db.py"]
  end
  python_app__by_T2daddress__db_T2epy --> data_store__database_mysql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `by-address/db.py`](by~2daddress/db~2epy.md) · No description yet. · uses 1, used by 0
