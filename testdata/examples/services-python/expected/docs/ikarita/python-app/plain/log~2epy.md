---
type: Part
title: "Python file plain/log.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python scripts `plain`](../plain.md) › Python file `plain/log.py`

# Python file `plain/log.py`

- Kind: Python file
- Code: [`plain/log.py`](../../../../plain/log.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../../data-store/database-sqlite.md) · exact · package `sqlite3` · [`plain/log.py:1`](../../../../plain/log.py#L1)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · package `stripe` · [`plain/log.py:3`](../../../../plain/log.py#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  python_app__plain__log_T2epy["Python file log.py"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  python_app__plain__log_T2epy --> data_store__database_sqlite
  python_app__plain__log_T2epy --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
