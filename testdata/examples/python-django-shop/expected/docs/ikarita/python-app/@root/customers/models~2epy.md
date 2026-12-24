---
type: Part
title: "Django models customers/models.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `customers`](../customers.md) › Django models `customers/models.py`

# Django models `customers/models.py`

- Kind: Django models
- Code: [`customers/models.py`](../../../../../customers/models.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `django` · [`customers/models.py:2`](../../../../../customers/models.py#L2)

## Used by

- [Django app `orders`](../orders.md) · approximate · 1 relation of a part inside · [`orders/models.py:10`](../../../../../orders/models.py#L10)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app___Aroot__customers__models_T2epy["Django models models.py"]:::this
  python_app___Aroot__orders["Django app orders"]:::outside
  python_app___Aroot__customers__models_T2epy --> data_store__database_postgresql
  python_app___Aroot__orders -.-> python_app___Aroot__customers__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
