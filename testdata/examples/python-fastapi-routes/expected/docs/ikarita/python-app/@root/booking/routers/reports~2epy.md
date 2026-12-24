---
type: Part
title: "FastAPI router booking/routers/reports.py"
description: "Makes the reports of a month."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `booking`](../../../@root.md) › [folder `booking`](../../booking.md) › [folder `booking/routers`](../routers.md) › FastAPI router `booking/routers/reports.py`

# FastAPI router `booking/routers/reports.py`

- Kind: FastAPI router
- Code: [`booking/routers/reports.py`](../../../../../../booking/routers/reports.py)

## What it does

> Makes the reports of a month.

## Entry points and pages

- REST `GET /api/v1…/{month}` · [`booking/routers/reports.py:10`](../../../../../../booking/routers/reports.py#L10)

## Uses

- [Python file `booking/config.py`](../config~2epy.md) · exact · import · [`booking/routers/reports.py:4`](../../../../../../booking/routers/reports.py#L4)

## Used by

- [FastAPI router `booking/api.py`](../api~2epy.md) · exact · import · [`booking/api.py:4`](../../../../../../booking/api.py#L4)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__api_T2epy["FastAPI router api.py"]:::outside
  python_app___Aroot__booking__config_T2epy["Python file config.py"]:::outside
  python_app___Aroot__booking__routers__reports_T2epy["FastAPI router reports.py"]:::this
  python_app___Aroot__booking__api_T2epy --> python_app___Aroot__booking__routers__reports_T2epy
  python_app___Aroot__booking__routers__reports_T2epy --> python_app___Aroot__booking__config_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
