---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- functions and classes that a signal, a plugin or a name in a string gives
- job schedules in code
  - [`bakery/celery.py:20`](../../bakery/celery.py#L20)
- jobs whose code is not on the map
  - [`bakery/celery.py:19`](../../bakery/celery.py#L19)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

1 of 5 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `bakery`](python-app/@root/bakery.md) · [`bakery/__init__.py`](../../bakery/__init__.py)

## The top of the repository

The top of the repository has 7 parts and 5 relations.

```mermaid
flowchart TB
  job__celery_beat_bake_bread>"Celery schedule bake-bread"]
  job__celery_beat_close_the_day>"Celery schedule close-the-day"]
  job__celery_beat_count_Uflour>"Celery schedule count_flour"]
  job__celery_beat_look_for_orders>"Celery schedule look-for-orders"]
  job__celery_beat_send_the_report>"Celery schedule send-the-report"]
  data_store__database_redis[("Redis database Redis")]
  python_app___Aroot("Python program bakery")
  job__celery_beat_bake_bread --> python_app___Aroot
  job__celery_beat_close_the_day --> python_app___Aroot
  job__celery_beat_count_Uflour --> python_app___Aroot
  job__celery_beat_look_for_orders --> python_app___Aroot
  python_app___Aroot --> data_store__database_redis
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [Celery schedule `bake-bread`](job/celery-beat-bake-bread.md) · Celery schedule. · uses 1, used by 0
- [Celery schedule `close-the-day`](job/celery-beat-close-the-day.md) · Celery schedule. · uses 1, used by 0
- [Celery schedule `count_flour`](job/celery-beat-count_flour.md) · Celery schedule. · uses 1, used by 0
- [Celery schedule `look-for-orders`](job/celery-beat-look-for-orders.md) · Celery schedule. · uses 1, used by 0
- [Celery schedule `send-the-report`](job/celery-beat-send-the-report.md) · Celery schedule. · uses 0, used by 0

### Row 2

- [Python program `bakery`](python-app/@root.md) · Takes the orders of a bakery. · uses 1, used by 4

### Row 3

- [Redis database `Redis`](data-store/database-redis.md) · Redis database. · uses 0, used by 1
