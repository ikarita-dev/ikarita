---
type: Part
title: "Python program ."
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Python program `.`

# Python program `.`

- Kind: Python program
- Code: [`requirements.txt`](../../../requirements.txt)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [scheduled job `evening-water`](../job/apscheduler-job-evening-water.md) · exact · 1 relation of a part inside · [`clock.py:9`](../../../clock.py#L9)
- [scheduled job `look_at_the_tank`](../job/apscheduler-job-look_at_the_tank.md) · exact · 1 relation of a part inside · [`clock.py:14`](../../../clock.py#L14)
- [scheduled job `morning-water`](../job/apscheduler-job-morning-water.md) · exact · 1 relation of a part inside · [`clock.py:8`](../../../clock.py#L8)
- [scheduled job `switch_on`](../job/apscheduler-job-switch_on.md) · exact · 1 relation of a part inside · [`clock.py:10`](../../../clock.py#L10)

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_evening_water>"scheduled job evening-water"]
  job__apscheduler_job_look_Uat_Uthe_Utank>"scheduled job look_at_the_tank"]
  job__apscheduler_job_morning_water>"scheduled job morning-water"]
  job__apscheduler_job_switch_Uon>"scheduled job switch_on"]
  python_app___Aroot("Python program ."):::this
  job__apscheduler_job_evening_water --> python_app___Aroot
  job__apscheduler_job_look_Uat_Uthe_Utank --> python_app___Aroot
  job__apscheduler_job_morning_water --> python_app___Aroot
  job__apscheduler_job_switch_Uon --> python_app___Aroot
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  job__apscheduler_job_evening_water>"scheduled job evening-water"]:::outside
  job__apscheduler_job_look_Uat_Uthe_Utank>"scheduled job look_at_the_tank"]:::outside
  job__apscheduler_job_morning_water>"scheduled job morning-water"]:::outside
  job__apscheduler_job_switch_Uon>"scheduled job switch_on"]:::outside
  subgraph python_app___Aroot ["Python program ."]
    python_app___Aroot__clock_T2epy["Python file clock.py"]
    python_app___Aroot__garden["folder garden"]
  end
  job__apscheduler_job_evening_water --> python_app___Aroot__garden
  job__apscheduler_job_look_Uat_Uthe_Utank --> python_app___Aroot__clock_T2epy
  job__apscheduler_job_morning_water --> python_app___Aroot__garden
  job__apscheduler_job_switch_Uon --> python_app___Aroot__garden
  python_app___Aroot__clock_T2epy --> python_app___Aroot__garden
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `clock.py`](@root/clock~2epy.md) · Starts the scheduler and keeps it running. · uses 1, used by 1

### Row 2

- [folder `garden`](@root/garden.md) · No description yet. · uses 0, used by 4
