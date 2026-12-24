---
type: Part
title: "scheduled job morning-water"
description: "Scheduled job."
x-ikarita-format: "1"
---

[Map](../README.md) › scheduled job `morning-water`

# scheduled job `morning-water`

- Kind: scheduled job
- Role: job
- Code: [`clock.py:8`](../../../clock.py#L8)

## What it does

- Schedule: `cron(hour=6, minute=30)`
- Command: `water_all`
- Schedule file: [`clock.py`](../../../clock.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Python program `.`](../python-app/@root.md) · exact · 1 relation of a part inside · [`clock.py:8`](../../../clock.py#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_morning_water>"scheduled job morning-water"]:::this
  python_app___Aroot("Python program .")
  job__apscheduler_job_morning_water --> python_app___Aroot
  classDef this stroke-width:3px
```
