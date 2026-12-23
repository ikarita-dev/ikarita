---
type: Part
title: "Celery tasks orders/tasks.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `orders`](../orders.md) › Celery tasks `orders/tasks.py`

# Celery tasks `orders/tasks.py`

- Kind: Celery tasks
- Code: [`orders/tasks.py`](../../../../../orders/tasks.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../data-store/database-redis.md) · exact · package `celery` · [`orders/tasks.py:1`](../../../../../orders/tasks.py#L1)
- [Django models `orders/models.py`](models~2epy.md) · exact · import · [`orders/tasks.py:7`](../../../../../orders/tasks.py#L7)

Indirect: 2 more parts, through the parts above.

## Used by

- [folder `orders/services`](services.md) · exact · 1 relation of a part inside · [`orders/services/refunds.py:5`](../../../../../orders/services/refunds.py#L5)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  python_app___Aroot__orders__models_T2epy["Django models models.py"]
  python_app___Aroot__orders__tasks_T2epy["Celery tasks tasks.py"]:::this
  python_app___Aroot__orders__services["folder services"]
  python_app___Aroot__orders__tasks_T2epy --> data_store__database_redis
  python_app___Aroot__orders__tasks_T2epy --> python_app___Aroot__orders__models_T2epy
  python_app___Aroot__orders__services --> python_app___Aroot__orders__tasks_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
