---
type: Part
title: "Python file bakery/tasks.py"
description: "The work that nobody waits for."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Python program `bakery`](../../@root.md) › [folder `bakery`](../bakery.md) › Python file `bakery/tasks.py`

# Python file `bakery/tasks.py`

- Kind: Python file
- Code: [`bakery/tasks.py`](../../../../../bakery/tasks.py)

## What it does

> The work that nobody waits for.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../data-store/database-redis.md) · exact · package `celery` · [`bakery/tasks.py:2`](../../../../../bakery/tasks.py#L2)

## Used by

- [Celery schedule `bake-bread`](../../../job/celery-beat-bake-bread.md) · exact · runs `bakery.tasks.bake` · [`bakery/celery.py:18`](../../../../../bakery/celery.py#L18)
- [Celery schedule `close-the-day`](../../../job/celery-beat-close-the-day.md) · exact · runs `bakery.tasks.close_day` · [`bakery/celery.py:13`](../../../../../bakery/celery.py#L13)
- [Celery schedule `count_flour`](../../../job/celery-beat-count_flour.md) · exact · runs `count_flour` · [`bakery/celery.py:26`](../../../../../bakery/celery.py#L26)
- [Celery schedule `look-for-orders`](../../../job/celery-beat-look-for-orders.md) · exact · runs `orders` · [`bakery/celery.py:17`](../../../../../bakery/celery.py#L17)
- [Python file `bakery/celery.py`](celery~2epy.md) · exact · import · [`bakery/celery.py:8`](../../../../../bakery/celery.py#L8)

## Neighbours

```mermaid
flowchart TB
  job__celery_beat_bake_bread>"Celery schedule bake-bread"]:::outside
  job__celery_beat_close_the_day>"Celery schedule close-the-day"]:::outside
  job__celery_beat_count_Uflour>"Celery schedule count_flour"]:::outside
  job__celery_beat_look_for_orders>"Celery schedule look-for-orders"]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  python_app___Aroot__bakery__celery_T2epy["Python file celery.py"]
  python_app___Aroot__bakery__tasks_T2epy["Python file tasks.py"]:::this
  job__celery_beat_bake_bread --> python_app___Aroot__bakery__tasks_T2epy
  job__celery_beat_close_the_day --> python_app___Aroot__bakery__tasks_T2epy
  job__celery_beat_count_Uflour --> python_app___Aroot__bakery__tasks_T2epy
  job__celery_beat_look_for_orders --> python_app___Aroot__bakery__tasks_T2epy
  python_app___Aroot__bakery__celery_T2epy --> python_app___Aroot__bakery__tasks_T2epy
  python_app___Aroot__bakery__tasks_T2epy --> data_store__database_redis
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
