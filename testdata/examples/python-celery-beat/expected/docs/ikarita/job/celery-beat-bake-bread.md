---
type: Part
title: "Celery schedule bake-bread"
description: "Celery schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Celery schedule `bake-bread`

# Celery schedule `bake-bread`

- Kind: Celery schedule
- Role: job
- Code: [`bakery/celery.py:18`](../../../bakery/celery.py#L18)

## What it does

- Schedule: `timedelta(hours=4)`
- Command: `bakery.tasks.bake`
- Schedule file: [`bakery/celery.py`](../../../bakery/celery.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Python program `bakery`](../python-app/@root.md) · exact · 1 relation of a part inside · [`bakery/celery.py:18`](../../../bakery/celery.py#L18)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__celery_beat_bake_bread>"Celery schedule bake-bread"]:::this
  python_app___Aroot("Python program bakery")
  job__celery_beat_bake_bread --> python_app___Aroot
  classDef this stroke-width:3px
```
