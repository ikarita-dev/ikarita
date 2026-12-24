---
type: Part
title: "FastAPI router booking/live.py"
description: "Sends each new booking to the open pages."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `booking`](../../@root.md) › [folder `booking`](../booking.md) › FastAPI router `booking/live.py`

# FastAPI router `booking/live.py`

- Kind: FastAPI router
- Code: [`booking/live.py`](../../../../../booking/live.py)

## What it does

> Sends each new booking to the open pages.

## Entry points and pages

- REST `WS /live/bookings` · [`booking/live.py:8`](../../../../../booking/live.py#L8)

## Uses

None.

## Used by

- [Python file `booking/main.py`](main~2epy.md) · exact · import · [`booking/main.py:6`](../../../../../booking/main.py#L6)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__live_T2epy["FastAPI router live.py"]:::this
  python_app___Aroot__booking__main_T2epy["Python file main.py"]
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__live_T2epy
  classDef this stroke-width:3px
```
