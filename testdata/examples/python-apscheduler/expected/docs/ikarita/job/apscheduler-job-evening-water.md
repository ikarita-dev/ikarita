---
type: Part
title: "scheduled job evening-water"
description: "Scheduled job."
x-ikarita-format: "1"
---

[Map](../README.md) › scheduled job `evening-water`

# scheduled job `evening-water`

- Kind: scheduled job
- Role: job
- Code: [`clock.py:9`](../../../clock.py#L9)

## What it does

- Schedule: `cron(hour=20)`
- Command: `water_all`
- Schedule file: [`clock.py`](../../../clock.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Python program `.`](../python-app/@root.md) · exact · 1 relation of a part inside · [`clock.py:9`](../../../clock.py#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_evening_water>"scheduled job evening-water"]:::this
  python_app___Aroot("Python program .")
  job__apscheduler_job_evening_water --> python_app___Aroot
  classDef this stroke-width:3px
```
