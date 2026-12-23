---
type: Part
title: "Redis database Redis"
description: "Redis database."
x-ikarita-format: "1"
---

[Map](../README.md) › Redis database `Redis`

# Redis database `Redis`

- Kind: Redis database
- Code: [`requirements.txt:3`](../../../requirements.txt#L3)

## Used for

`. › app ›`

- [Python file `app/cache.py`](../python-app/@root/app/cache~2epy.md): Keeps the last notes in memory. Package `redis`.

## What it does

- Package: `redis ==8.2.1 in requirements.txt`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Flask app `.`](../python-app/@root.md) · exact · package `redis`, and 1 relation of a part inside · [`requirements.txt:3`](../../../requirements.txt#L3)

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::this
  python_app___Aroot("Flask app . · website")
  python_app___Aroot --> data_store__database_redis
  classDef this stroke-width:3px
```
