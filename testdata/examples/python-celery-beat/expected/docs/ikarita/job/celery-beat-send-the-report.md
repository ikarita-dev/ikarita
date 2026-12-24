---
type: Part
title: "Celery schedule send-the-report"
description: "Celery schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Celery schedule `send-the-report`

# Celery schedule `send-the-report`

- Kind: Celery schedule
- Role: job
- Code: [`bakery/celery.py:19`](../../../bakery/celery.py#L19)

## What it does

- Schedule: `crontab(minute=0)`
- Command: `bakery_reports.tasks.send`
- Schedule file: [`bakery/celery.py`](../../../bakery/celery.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

None.

## Used by

None.

## Neighbours

None.
