---
type: Part
title: "FastAPI router booking/api.py"
description: "Collects the routers of the first version of the API."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `booking`](../../@root.md) › [folder `booking`](../booking.md) › FastAPI router `booking/api.py`

# FastAPI router `booking/api.py`

- Kind: FastAPI router
- Code: [`booking/api.py`](../../../../../booking/api.py)

## What it does

> Collects the routers of the first version of the API.

## Entry points and pages

None.

## Uses

- [folder `booking/routers`](routers.md) · exact · 2 relations of parts inside · [`booking/api.py:4`](../../../../../booking/api.py#L4)

Indirect: 2 more parts, through the parts above.

## Used by

- [Python file `booking/main.py`](main~2epy.md) · exact · import · [`booking/main.py:7`](../../../../../booking/main.py#L7)

## Addresses to check

- `/api/v1/rooms`, `/api/v1/rooms/`, `/api/v1/rooms/{room_id}`, `/api/v1…/{month}`, `/old/rooms`, `/old/rooms/`, `/old/rooms/{room_id}`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__api_T2epy["FastAPI router api.py"]:::this
  python_app___Aroot__booking__main_T2epy["Python file main.py"]
  python_app___Aroot__booking__routers["folder routers"]
  python_app___Aroot__booking__api_T2epy --> python_app___Aroot__booking__routers
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__api_T2epy
  classDef this stroke-width:3px
```
