---
type: Part
title: "Python file library/db.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › Python file `library/db.py`

# Python file `library/db.py`

- Kind: Python file
- Code: [`library/db.py`](../../../../../library/db.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · package `sqlalchemy` · [`library/db.py:1`](../../../../../library/db.py#L1)

## Used by

- [FastAPI router `library/notices.py`](notices~2epy.md) · exact · import · [`library/notices.py:4`](../../../../../library/notices.py#L4)
- [FastAPI router `library/routes.py`](routes~2epy.md) · exact · import · [`library/routes.py:9`](../../../../../library/routes.py#L9)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/any/{kind}`, `/loans`, `/loans/{key}`, `/members`, `/members/old`, `/members/{key}`, `/notices/{member}`, `/notices/{member}/clean`, `/tags/{key}`, `/tools`, `/tools/names`, `/tools/{key}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__db_T2epy["Python file db.py"]:::this
  python_app___Aroot__library__notices_T2epy["FastAPI router notices.py"]
  python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]
  python_app___Aroot__library__db_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__notices_T2epy --> python_app___Aroot__library__db_T2epy
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__db_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
