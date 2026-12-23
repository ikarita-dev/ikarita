---
type: Part
title: "Python file app/cache.py"
description: "Keeps the last notes in memory."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Flask app `.`](../../@root.md) › [folder `app`](../app.md) › Python file `app/cache.py`

# Python file `app/cache.py`

- Kind: Python file
- Code: [`app/cache.py`](../../../../../app/cache.py)

## What it does

> Keeps the last notes in memory.

## Entry points and pages

None.

## Uses

- [Redis database `Redis`](../../../data-store/database-redis.md) · exact · package `redis` · [`app/cache.py:3`](../../../../../app/cache.py#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  python_app___Aroot__app__cache_T2epy["Python file cache.py"]:::this
  python_app___Aroot__app__cache_T2epy --> data_store__database_redis
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
