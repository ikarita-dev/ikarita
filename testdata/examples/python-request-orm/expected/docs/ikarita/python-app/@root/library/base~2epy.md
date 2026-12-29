---
type: Part
title: "database models library/base.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `library`](../../@root.md) › [folder `library`](../library.md) › database models `library/base.py`

# database models `library/base.py`

- Kind: database models
- Code: [`library/base.py`](../../../../../library/base.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../../data-store/database-sqlite.md) · exact · package `sqlalchemy` · [`library/base.py:1`](../../../../../library/base.py#L1)

## Used by

- [database models `library/models.py`](models~2epy.md) · exact · import · [`library/models.py:6`](../../../../../library/models.py#L6)
- [folder `library/old`](old.md) · exact · 1 relation of a part inside · [`library/old/models.py:3`](../../../../../library/old/models.py#L3)

Indirect: 4 more parts, through the parts above.

## Addresses to check

- `/members/{key}`, `/tags/{key}`, `/tools/{key}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app___Aroot__library__base_T2epy["database models base.py"]:::this
  python_app___Aroot__library__models_T2epy["database models models.py"]
  python_app___Aroot__library__old["folder old"]
  python_app___Aroot__library__base_T2epy --> data_store__database_sqlite
  python_app___Aroot__library__models_T2epy --> python_app___Aroot__library__base_T2epy
  python_app___Aroot__library__old --> python_app___Aroot__library__base_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
