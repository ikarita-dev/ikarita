---
type: Part
title: "Python file garden/light.py"
description: "Switches the lamps."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Python program `.`](../../@root.md) › [folder `garden`](../garden.md) › Python file `garden/light.py`

# Python file `garden/light.py`

- Kind: Python file
- Code: [`garden/light.py`](../../../../../garden/light.py)

## What it does

> Switches the lamps.

## Entry points and pages

None.

## Uses

None.

## Used by

- [scheduled job `switch_on`](../../../job/apscheduler-job-switch_on.md) · exact · runs `switch_on` · [`clock.py:10`](../../../../../clock.py#L10)
- [Python file `clock.py`](../clock~2epy.md) · exact · import · [`clock.py:5`](../../../../../clock.py#L5)

## Neighbours

```mermaid
flowchart TB
  job__apscheduler_job_switch_Uon>"scheduled job switch_on"]:::outside
  python_app___Aroot__clock_T2epy["Python file clock.py"]:::outside
  python_app___Aroot__garden__light_T2epy["Python file light.py"]:::this
  job__apscheduler_job_switch_Uon --> python_app___Aroot__garden__light_T2epy
  python_app___Aroot__clock_T2epy --> python_app___Aroot__garden__light_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
