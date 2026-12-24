---
type: Part
title: "folder bakery"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python program `bakery`](../@root.md) › folder `bakery`

# folder `bakery`

- Kind: folder
- Code: [`bakery/__init__.py`](../../../../bakery/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../data-store/database-redis.md) · exact · 2 relations of parts inside · [`bakery/celery.py:4`](../../../../bakery/celery.py#L4)

## Used by

- [Celery schedule `bake-bread`](../../job/celery-beat-bake-bread.md) · exact · 1 relation of a part inside · [`bakery/celery.py:18`](../../../../bakery/celery.py#L18)
- [Celery schedule `close-the-day`](../../job/celery-beat-close-the-day.md) · exact · 1 relation of a part inside · [`bakery/celery.py:13`](../../../../bakery/celery.py#L13)
- [Celery schedule `count_flour`](../../job/celery-beat-count_flour.md) · exact · 1 relation of a part inside · [`bakery/celery.py:26`](../../../../bakery/celery.py#L26)
- [Celery schedule `look-for-orders`](../../job/celery-beat-look-for-orders.md) · exact · 1 relation of a part inside · [`bakery/celery.py:17`](../../../../bakery/celery.py#L17)

## Neighbours

```mermaid
flowchart TB
  job__celery_beat_bake_bread>"Celery schedule bake-bread"]:::outside
  job__celery_beat_close_the_day>"Celery schedule close-the-day"]:::outside
  job__celery_beat_count_Uflour>"Celery schedule count_flour"]:::outside
  job__celery_beat_look_for_orders>"Celery schedule look-for-orders"]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  python_app___Aroot__bakery["folder bakery"]:::this
  job__celery_beat_bake_bread --> python_app___Aroot__bakery
  job__celery_beat_close_the_day --> python_app___Aroot__bakery
  job__celery_beat_count_Uflour --> python_app___Aroot__bakery
  job__celery_beat_look_for_orders --> python_app___Aroot__bakery
  python_app___Aroot__bakery --> data_store__database_redis
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 5 related parts outside and 8 relations.

```mermaid
flowchart TB
  job__celery_beat_bake_bread>"Celery schedule bake-bread"]:::outside
  job__celery_beat_close_the_day>"Celery schedule close-the-day"]:::outside
  job__celery_beat_count_Uflour>"Celery schedule count_flour"]:::outside
  job__celery_beat_look_for_orders>"Celery schedule look-for-orders"]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  subgraph python_app___Aroot__bakery ["folder bakery"]
    python_app___Aroot__bakery__celery_T2epy["Python file celery.py"]
    python_app___Aroot__bakery__settings_T2epy["Python file settings.py"]
    python_app___Aroot__bakery__tasks_T2epy["Python file tasks.py"]
  end
  job__celery_beat_bake_bread --> python_app___Aroot__bakery__tasks_T2epy
  job__celery_beat_close_the_day --> python_app___Aroot__bakery__tasks_T2epy
  job__celery_beat_count_Uflour --> python_app___Aroot__bakery__tasks_T2epy
  job__celery_beat_look_for_orders --> python_app___Aroot__bakery__tasks_T2epy
  python_app___Aroot__bakery__celery_T2epy --> data_store__database_redis
  python_app___Aroot__bakery__celery_T2epy --> python_app___Aroot__bakery__settings_T2epy
  python_app___Aroot__bakery__celery_T2epy --> python_app___Aroot__bakery__tasks_T2epy
  python_app___Aroot__bakery__tasks_T2epy --> data_store__database_redis
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `bakery/celery.py`](bakery/celery~2epy.md) · Starts Celery and says when each task runs. · uses 3, used by 0

### Row 2

- [Python file `bakery/settings.py`](bakery/settings~2epy.md) · Reads the settings from the environment. · uses 0, used by 1
- [Python file `bakery/tasks.py`](bakery/tasks~2epy.md) · The work that nobody waits for. · uses 1, used by 5
