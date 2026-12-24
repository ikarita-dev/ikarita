---
type: Part
title: "Python file booking/config.py"
description: "Reads the settings of the app from the environment."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `booking`](../../@root.md) › [folder `booking`](../booking.md) › Python file `booking/config.py`

# Python file `booking/config.py`

- Kind: Python file
- Code: [`booking/config.py`](../../../../../booking/config.py)

## What it does

> Reads the settings of the app from the environment.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Python file `booking/main.py`](main~2epy.md) · exact · import · [`booking/main.py:8`](../../../../../booking/main.py#L8)
- [folder `booking/routers`](routers.md) · exact · 1 relation of a part inside · [`booking/routers/reports.py:4`](../../../../../booking/routers/reports.py#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__config_T2epy["Python file config.py"]:::this
  python_app___Aroot__booking__main_T2epy["Python file main.py"]
  python_app___Aroot__booking__routers["folder routers"]
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__config_T2epy
  python_app___Aroot__booking__routers --> python_app___Aroot__booking__config_T2epy
  classDef this stroke-width:3px
```
