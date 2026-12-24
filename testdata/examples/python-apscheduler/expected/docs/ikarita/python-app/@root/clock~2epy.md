---
type: Part
title: "Python file clock.py"
description: "Starts the scheduler and keeps it running."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Python program `.`](../@root.md) › Python file `clock.py`

# Python file `clock.py`

- Kind: Python file
- Code: [`clock.py`](../../../../clock.py)

## What it does

> Starts the scheduler and keeps it running.

## Entry points and pages

None.

## Uses

- [folder `garden`](garden.md) · exact · 2 relations of parts inside · [`clock.py:5`](../../../../clock.py#L5)

## Used by

- [scheduled job `look_at_the_tank`](../../job/apscheduler-job-look_at_the_tank.md) · exact · runs `look_at_the_tank` · [`clock.py:14`](../../../../clock.py#L14)

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_look_Uat_Uthe_Utank>"scheduled job look_at_the_tank"]:::outside
  python_app___Aroot__clock_T2epy["Python file clock.py"]:::this
  python_app___Aroot__garden["folder garden"]
  job__apscheduler_job_look_Uat_Uthe_Utank --> python_app___Aroot__clock_T2epy
  python_app___Aroot__clock_T2epy --> python_app___Aroot__garden
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
