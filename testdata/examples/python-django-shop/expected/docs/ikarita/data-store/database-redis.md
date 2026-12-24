---
type: Part
title: "Redis database Redis"
description: "Redis database."
x-ikarita-format: "1"
---

[Map](../README.md) › Redis database `Redis`

# Redis database `Redis`

- Kind: Redis database
- Code: [`pyproject.toml:9`](../../../pyproject.toml#L9)

## Used for

`shop › orders ›`

- [Celery tasks `orders/tasks.py`](../python-app/@root/orders/tasks~2epy.md): No description yet. Package `celery`.

## What it does

- Package: `celery >=5.7 in pyproject.toml`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Django project `shop`](../python-app/@root.md) · exact · package `celery`, and 1 relation of a part inside · [`pyproject.toml:9`](../../../pyproject.toml#L9)

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::this
  python_app___Aroot("Django project shop · website")
  python_app___Aroot --> data_store__database_redis
  classDef this stroke-width:3px
```
