---
type: Part
title: "folder dags/sales"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Airflow project `.`](../../@root.md) › [folder `dags`](../dags.md) › folder `dags/sales`

# folder `dags/sales`

- Kind: folder
- Code: [`dags/sales/__init__.py`](../../../../../dags/sales/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Python file `dags/daily_sales.py`](daily_sales~2epy.md) · exact · 1 relation of a part inside · [`dags/daily_sales.py:7`](../../../../../dags/daily_sales.py#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__dags__daily_Usales_T2epy["Python file daily_sales.py"]
  python_app___Aroot__dags__sales["folder sales"]:::this
  python_app___Aroot__dags__daily_Usales_T2epy --> python_app___Aroot__dags__sales
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app___Aroot__dags__daily_Usales_T2epy["Python file daily_sales.py"]:::outside
  subgraph python_app___Aroot__dags__sales ["folder sales"]
    python_app___Aroot__dags__sales__add_Uup_T2epy["Python file add_up.py"]
  end
  python_app___Aroot__dags__daily_Usales_T2epy --> python_app___Aroot__dags__sales__add_Uup_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `dags/sales/add_up.py`](sales/add_up~2epy.md) · Adds up one day of sales. · uses 0, used by 1
