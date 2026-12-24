---
type: Part
title: "Python program bakery"
description: "Takes the orders of a bakery."
x-ikarita-format: "1"
---

[Map](../README.md) › Python program `bakery`

# Python program `bakery`

- Kind: Python program
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `celery`

## What it does

The `description` in `pyproject.toml`: Takes the orders of a bakery.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../data-store/database-redis.md) · exact · package `celery`, and 2 relations of parts inside · [`pyproject.toml:4`](../../../pyproject.toml#L4)

## Used by

- [Celery schedule `bake-bread`](../job/celery-beat-bake-bread.md) · exact · 1 relation of a part inside · [`bakery/celery.py:18`](../../../bakery/celery.py#L18)
- [Celery schedule `close-the-day`](../job/celery-beat-close-the-day.md) · exact · 1 relation of a part inside · [`bakery/celery.py:13`](../../../bakery/celery.py#L13)
- [Celery schedule `count_flour`](../job/celery-beat-count_flour.md) · exact · 1 relation of a part inside · [`bakery/celery.py:26`](../../../bakery/celery.py#L26)
- [Celery schedule `look-for-orders`](../job/celery-beat-look-for-orders.md) · exact · 1 relation of a part inside · [`bakery/celery.py:17`](../../../bakery/celery.py#L17)

## Neighbours

```mermaid
flowchart TB
  job__celery_beat_bake_bread>"Celery schedule bake-bread"]
  job__celery_beat_close_the_day>"Celery schedule close-the-day"]
  job__celery_beat_count_Uflour>"Celery schedule count_flour"]
  job__celery_beat_look_for_orders>"Celery schedule look-for-orders"]
  data_store__database_redis[("Redis database Redis")]
  python_app___Aroot("Python program bakery"):::this
  job__celery_beat_bake_bread --> python_app___Aroot
  job__celery_beat_close_the_day --> python_app___Aroot
  job__celery_beat_count_Uflour --> python_app___Aroot
  job__celery_beat_look_for_orders --> python_app___Aroot
  python_app___Aroot --> data_store__database_redis
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  job__celery_beat_bake_bread>"Celery schedule bake-bread"]:::outside
  job__celery_beat_close_the_day>"Celery schedule close-the-day"]:::outside
  job__celery_beat_count_Uflour>"Celery schedule count_flour"]:::outside
  job__celery_beat_look_for_orders>"Celery schedule look-for-orders"]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  subgraph python_app___Aroot ["Python program bakery"]
    python_app___Aroot__bakery["folder bakery"]
  end
  job__celery_beat_bake_bread --> python_app___Aroot__bakery
  job__celery_beat_close_the_day --> python_app___Aroot__bakery
  job__celery_beat_count_Uflour --> python_app___Aroot__bakery
  job__celery_beat_look_for_orders --> python_app___Aroot__bakery
  python_app___Aroot__bakery --> data_store__database_redis
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `bakery`](@root/bakery.md) · No description yet. · uses 1, used by 4
