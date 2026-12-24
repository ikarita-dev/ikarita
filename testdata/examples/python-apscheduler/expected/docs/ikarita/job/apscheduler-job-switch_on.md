---
type: Part
title: "scheduled job switch_on"
description: "Scheduled job."
x-ikarita-format: "1"
---

[Map](../README.md) › scheduled job `switch_on`

# scheduled job `switch_on`

- Kind: scheduled job
- Role: job
- Code: [`clock.py:10`](../../../clock.py#L10)

## What it does

- Schedule: `CronTrigger.from_crontab("0 21 * * *", timezone="Europe/Lisbon")`
- Command: `switch_on`
- Schedule file: [`clock.py`](../../../clock.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Python program `.`](../python-app/@root.md) · exact · 1 relation of a part inside · [`clock.py:10`](../../../clock.py#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_switch_Uon>"scheduled job switch_on"]:::this
  python_app___Aroot("Python program .")
  job__apscheduler_job_switch_Uon --> python_app___Aroot
  classDef this stroke-width:3px
```
