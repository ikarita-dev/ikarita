---
type: Part
title: "Django models orders/models.py"
description: "The orders of a seller, with their lines."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `orders`](../orders.md) › Django models `orders/models.py`

# Django models `orders/models.py`

- Kind: Django models
- Code: [`orders/models.py`](../../../../../orders/models.py)

## What it does

> The orders of a seller, with their lines.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `django` · [`orders/models.py:4`](../../../../../orders/models.py#L4)
- [Django app `customers`](../customers.md) · approximate · 1 relation of a part inside · [`orders/models.py:10`](../../../../../orders/models.py#L10)

## Used by

- [Django admin `orders/admin.py`](admin~2epy.md) · exact · import · [`orders/admin.py:3`](../../../../../orders/admin.py#L3)
- [API serializers `orders/serializers.py`](serializers~2epy.md) · exact · import · [`orders/serializers.py:3`](../../../../../orders/serializers.py#L3)
- [Celery tasks `orders/tasks.py`](tasks~2epy.md) · exact · import · [`orders/tasks.py:7`](../../../../../orders/tasks.py#L7)
- [Django views `orders/views.py`](views~2epy.md) · exact · import · [`orders/views.py:3`](../../../../../orders/views.py#L3)
- [folder `orders/management`](management.md) · exact · 1 relation of a part inside · [`orders/management/commands/close_orders.py:3`](../../../../../orders/management/commands/close_orders.py#L3)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  python_app___Aroot__orders__admin_T2epy["Django admin admin.py"]
  python_app___Aroot__orders__models_T2epy["Django models models.py"]:::this
  python_app___Aroot__orders__serializers_T2epy["API serializers serializers.py"]
  python_app___Aroot__orders__tasks_T2epy["Celery tasks tasks.py"]
  python_app___Aroot__orders__views_T2epy["Django views views.py"]
  python_app___Aroot__customers["Django app customers"]:::outside
  python_app___Aroot__orders__management["folder management"]
  python_app___Aroot__orders__admin_T2epy --> python_app___Aroot__orders__models_T2epy
  python_app___Aroot__orders__models_T2epy --> data_store__database_postgresql
  python_app___Aroot__orders__models_T2epy -.-> python_app___Aroot__customers
  python_app___Aroot__orders__serializers_T2epy --> python_app___Aroot__orders__models_T2epy
  python_app___Aroot__orders__tasks_T2epy --> python_app___Aroot__orders__models_T2epy
  python_app___Aroot__orders__views_T2epy --> python_app___Aroot__orders__models_T2epy
  python_app___Aroot__orders__management --> python_app___Aroot__orders__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
