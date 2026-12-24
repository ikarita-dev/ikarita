---
type: Part
title: "Django app customers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `shop`](../@root.md) › Django app `customers`

# Django app `customers`

- Kind: Django app
- Code: [`customers/__init__.py`](../../../../customers/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`customers/models.py:2`](../../../../customers/models.py#L2)

## Used by

- [Django app `orders`](orders.md) · approximate · 1 relation of a part inside · [`orders/models.py:10`](../../../../orders/models.py#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app___Aroot__customers["Django app customers"]:::this
  python_app___Aroot__orders["Django app orders"]
  python_app___Aroot__customers --> data_store__database_postgresql
  python_app___Aroot__orders -.-> python_app___Aroot__customers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app___Aroot__orders["Django app orders"]:::outside
  subgraph python_app___Aroot__customers ["Django app customers"]
    python_app___Aroot__customers__models_T2epy["Django models models.py"]
  end
  python_app___Aroot__customers__models_T2epy --> data_store__database_postgresql
  python_app___Aroot__orders -.-> python_app___Aroot__customers__models_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django models `customers/models.py`](customers/models~2epy.md) · No description yet. · uses 1, used by 1
