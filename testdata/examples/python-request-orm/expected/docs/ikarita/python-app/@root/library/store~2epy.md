---
type: Part
title: "Python file library/store.py"
description: "A store of any class: the code says the class only when it runs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › Python file `library/store.py`

# Python file `library/store.py`

- Kind: Python file
- Code: [`library/store.py`](../../../../../library/store.py)

## What it does

> A store of any class: the code says the class only when it runs.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · package `sqlalchemy` · [`library/store.py:1`](../../../../../library/store.py#L1)

## Used by

- [FastAPI router `library/routes.py`](routes~2epy.md) · exact · import · [`library/routes.py:12`](../../../../../library/routes.py#L12)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `/any/{kind}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__routes_T2epy["FastAPI router routes.py"]
  python_app___Aroot__library__store_T2epy["Python file store.py"]:::this
  python_app___Aroot__library__routes_T2epy --> python_app___Aroot__library__store_T2epy
  python_app___Aroot__library__store_T2epy --> data_store__database_sqlite
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
