---
type: Part
title: "Celery schedule close-the-day"
description: "Celery schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Celery schedule `close-the-day`

# Celery schedule `close-the-day`

- Kind: Celery schedule
- Role: job
- Code: [`bakery/celery.py:13`](../../../bakery/celery.py#L13)

## What it does

- Schedule: `crontab(hour=19, minute=30)`
- Command: `bakery.tasks.close_day`
- Schedule file: [`bakery/celery.py`](../../../bakery/celery.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Python program `bakery`](../python-app/@root.md) · exact · 1 relation of a part inside · [`bakery/celery.py:13`](../../../bakery/celery.py#L13)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__celery_beat_close_the_day>"Celery schedule close-the-day"]:::this
  python_app___Aroot("Python program bakery")
  job__celery_beat_close_the_day --> python_app___Aroot
  classDef this stroke-width:3px
```
