---
type: Part
title: "FastAPI router booking/routers/desks.py"
description: "Lists the desks of a room."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `booking`](../../../@root.md) › [folder `booking`](../../booking.md) › [folder `booking/routers`](../routers.md) › FastAPI router `booking/routers/desks.py`

# FastAPI router `booking/routers/desks.py`

- Kind: FastAPI router
- Code: [`booking/routers/desks.py`](../../../../../../booking/routers/desks.py)

## What it does

> Lists the desks of a room.

## Entry points and pages

- REST `GET /desks` · [`booking/routers/desks.py:9`](../../../../../../booking/routers/desks.py#L9)
- REST `GET /desks/{desk_id}` · [`booking/routers/desks.py:14`](../../../../../../booking/routers/desks.py#L14)

## Uses

None.

## Used by

- [Python file `booking/main.py`](../main~2epy.md) · exact · import · [`booking/main.py:10`](../../../../../../booking/main.py#L10)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__main_T2epy["Python file main.py"]:::outside
  python_app___Aroot__booking__routers__desks_T2epy["FastAPI router desks.py"]:::this
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__routers__desks_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
