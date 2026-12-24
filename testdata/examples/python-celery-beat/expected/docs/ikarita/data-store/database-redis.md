---
type: Part
title: "Redis database Redis"
description: "Redis database."
x-ikarita-format: "1"
---

[Map](../README.md) › Redis database `Redis`

# Redis database `Redis`

- Kind: Redis database
- Code: [`pyproject.toml:4`](../../../pyproject.toml#L4)

## Used for

`bakery › bakery ›`

- [Python file `bakery/celery.py`](../python-app/@root/bakery/celery~2epy.md): Starts Celery and says when each task runs. Package `celery`.
- [Python file `bakery/tasks.py`](../python-app/@root/bakery/tasks~2epy.md): The work that nobody waits for. Package `celery`.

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

- [Python program `bakery`](../python-app/@root.md) · exact · package `celery`, and 2 relations of parts inside · [`pyproject.toml:4`](../../../pyproject.toml#L4)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::this
  python_app___Aroot("Python program bakery")
  python_app___Aroot --> data_store__database_redis
  classDef this stroke-width:3px
```
