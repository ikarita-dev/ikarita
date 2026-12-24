---
type: Part
title: "folder garden"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python program `.`](../@root.md) › folder `garden`

# folder `garden`

- Kind: folder
- Code: [`garden/__init__.py`](../../../../garden/__init__.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [scheduled job `evening-water`](../../job/apscheduler-job-evening-water.md) · exact · 1 relation of a part inside · [`clock.py:9`](../../../../clock.py#L9)
- [scheduled job `morning-water`](../../job/apscheduler-job-morning-water.md) · exact · 1 relation of a part inside · [`clock.py:8`](../../../../clock.py#L8)
- [scheduled job `switch_on`](../../job/apscheduler-job-switch_on.md) · exact · 1 relation of a part inside · [`clock.py:10`](../../../../clock.py#L10)
- [Python file `clock.py`](clock~2epy.md) · exact · 2 relations of parts inside · [`clock.py:5`](../../../../clock.py#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_evening_water>"scheduled job evening-water"]:::outside
  job__apscheduler_job_morning_water>"scheduled job morning-water"]:::outside
  job__apscheduler_job_switch_Uon>"scheduled job switch_on"]:::outside
  python_app___Aroot__clock_T2epy["Python file clock.py"]
  python_app___Aroot__garden["folder garden"]:::this
  job__apscheduler_job_evening_water --> python_app___Aroot__garden
  job__apscheduler_job_morning_water --> python_app___Aroot__garden
  job__apscheduler_job_switch_Uon --> python_app___Aroot__garden
  python_app___Aroot__clock_T2epy --> python_app___Aroot__garden
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  job__apscheduler_job_evening_water>"scheduled job evening-water"]:::outside
  job__apscheduler_job_morning_water>"scheduled job morning-water"]:::outside
  job__apscheduler_job_switch_Uon>"scheduled job switch_on"]:::outside
  python_app___Aroot__clock_T2epy["Python file clock.py"]:::outside
  subgraph python_app___Aroot__garden ["folder garden"]
    python_app___Aroot__garden__light_T2epy["Python file light.py"]
    python_app___Aroot__garden__water_T2epy["Python file water.py"]
  end
  job__apscheduler_job_evening_water --> python_app___Aroot__garden__water_T2epy
  job__apscheduler_job_morning_water --> python_app___Aroot__garden__water_T2epy
  job__apscheduler_job_switch_Uon --> python_app___Aroot__garden__light_T2epy
  python_app___Aroot__clock_T2epy --> python_app___Aroot__garden__light_T2epy
  python_app___Aroot__clock_T2epy --> python_app___Aroot__garden__water_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `garden/light.py`](garden/light~2epy.md) · Switches the lamps. · uses 0, used by 2
- [Python file `garden/water.py`](garden/water~2epy.md) · Waters the plants. · uses 0, used by 3
