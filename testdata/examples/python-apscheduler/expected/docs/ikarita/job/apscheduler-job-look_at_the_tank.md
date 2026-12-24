---
type: Part
title: "scheduled job look_at_the_tank"
description: "Scheduled job."
x-ikarita-format: "1"
---

[Map](../README.md) › scheduled job `look_at_the_tank`

# scheduled job `look_at_the_tank`

- Kind: scheduled job
- Role: job
- Code: [`clock.py:14`](../../../clock.py#L14)

## What it does

- Schedule: `interval(minutes=10)`
- Command: `look_at_the_tank`
- Schedule file: [`clock.py`](../../../clock.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Python program `.`](../python-app/@root.md) · exact · 1 relation of a part inside · [`clock.py:14`](../../../clock.py#L14)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_look_Uat_Uthe_Utank>"scheduled job look_at_the_tank"]:::this
  python_app___Aroot("Python program .")
  job__apscheduler_job_look_Uat_Uthe_Utank --> python_app___Aroot
  classDef this stroke-width:3px
```
