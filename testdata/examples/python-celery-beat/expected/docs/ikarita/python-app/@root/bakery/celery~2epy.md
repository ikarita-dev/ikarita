---
type: Part
title: "Python file bakery/celery.py"
description: "Starts Celery and says when each task runs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Python program `bakery`](../../@root.md) › [folder `bakery`](../bakery.md) › Python file `bakery/celery.py`

# Python file `bakery/celery.py`

- Kind: Python file
- Code: [`bakery/celery.py`](../../../../../bakery/celery.py)

## What it does

> Starts Celery and says when each task runs.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../data-store/database-redis.md) · exact · package `celery` · [`bakery/celery.py:4`](../../../../../bakery/celery.py#L4)
- [Python file `bakery/settings.py`](settings~2epy.md) · exact · import · [`bakery/celery.py:7`](../../../../../bakery/celery.py#L7)
- [Python file `bakery/tasks.py`](tasks~2epy.md) · exact · import · [`bakery/celery.py:8`](../../../../../bakery/celery.py#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  python_app___Aroot__bakery__celery_T2epy["Python file celery.py"]:::this
  python_app___Aroot__bakery__settings_T2epy["Python file settings.py"]
  python_app___Aroot__bakery__tasks_T2epy["Python file tasks.py"]
  python_app___Aroot__bakery__celery_T2epy --> data_store__database_redis
  python_app___Aroot__bakery__celery_T2epy --> python_app___Aroot__bakery__settings_T2epy
  python_app___Aroot__bakery__celery_T2epy --> python_app___Aroot__bakery__tasks_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
