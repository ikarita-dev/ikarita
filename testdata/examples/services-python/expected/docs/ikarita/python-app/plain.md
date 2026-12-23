---
type: Part
title: "Python scripts plain"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python scripts `plain`

# Python scripts `plain`

- Kind: Python scripts
- Output: binary
- Code: [`plain/log.py`](../../../plain/log.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · 1 relation of a part inside · [`plain/log.py:1`](../../../plain/log.py#L1)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`plain/log.py:3`](../../../plain/log.py#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]
  python_app__plain("Python scripts plain · binary"):::this
  outside_service__service_stripe[/"payment service Stripe"/]
  python_app__plain --> data_store__database_sqlite
  python_app__plain --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_sqlite[("SQLite database SQLite")]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph python_app__plain ["Python scripts plain · binary"]
    python_app__plain__log_T2epy["Python file log.py"]
  end
  python_app__plain__log_T2epy --> data_store__database_sqlite
  python_app__plain__log_T2epy --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `plain/log.py`](plain/log~2epy.md) · No description yet. · uses 2, used by 0
