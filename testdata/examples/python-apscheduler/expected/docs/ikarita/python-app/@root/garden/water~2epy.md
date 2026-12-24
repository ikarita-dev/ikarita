---
type: Part
title: "Python file garden/water.py"
description: "Waters the plants."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Python program `.`](../../@root.md) › [folder `garden`](../garden.md) › Python file `garden/water.py`

# Python file `garden/water.py`

- Kind: Python file
- Code: [`garden/water.py`](../../../../../garden/water.py)

## What it does

> Waters the plants.

## Entry points and pages

None.

## Uses

None.

## Used by

- [scheduled job `evening-water`](../../../job/apscheduler-job-evening-water.md) · exact · runs `water_all` · [`clock.py:9`](../../../../../clock.py#L9)
- [scheduled job `morning-water`](../../../job/apscheduler-job-morning-water.md) · exact · runs `water_all` · [`clock.py:8`](../../../../../clock.py#L8)
- [Python file `clock.py`](../clock~2epy.md) · exact · import · [`clock.py:5`](../../../../../clock.py#L5)

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_evening_water>"scheduled job evening-water"]:::outside
  job__apscheduler_job_morning_water>"scheduled job morning-water"]:::outside
  python_app___Aroot__clock_T2epy["Python file clock.py"]:::outside
  python_app___Aroot__garden__water_T2epy["Python file water.py"]:::this
  job__apscheduler_job_evening_water --> python_app___Aroot__garden__water_T2epy
  job__apscheduler_job_morning_water --> python_app___Aroot__garden__water_T2epy
  python_app___Aroot__clock_T2epy --> python_app___Aroot__garden__water_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
