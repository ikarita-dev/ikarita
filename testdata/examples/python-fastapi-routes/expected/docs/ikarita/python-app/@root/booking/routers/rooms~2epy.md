---
type: Part
title: "FastAPI router booking/routers/rooms.py"
description: "Lists the rooms and changes one room."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [FastAPI app `booking`](../../../@root.md) › [folder `booking`](../../booking.md) › [folder `booking/routers`](../routers.md) › FastAPI router `booking/routers/rooms.py`

# FastAPI router `booking/routers/rooms.py`

- Kind: FastAPI router
- Code: [`booking/routers/rooms.py`](../../../../../../booking/routers/rooms.py)

## What it does

> Lists the rooms and changes one room.

## Entry points and pages

- REST `DELETE /api/v1/rooms/{room_id}` · [`booking/routers/rooms.py:30`](../../../../../../booking/routers/rooms.py#L30)
- REST `DELETE /old/rooms/{room_id}` · [`booking/routers/rooms.py:30`](../../../../../../booking/routers/rooms.py#L30)
- REST `GET /api/v1/rooms` · [`booking/routers/rooms.py:10`](../../../../../../booking/routers/rooms.py#L10)
- REST `GET /old/rooms` · [`booking/routers/rooms.py:10`](../../../../../../booking/routers/rooms.py#L10)
- REST `PATCH /api/v1/rooms/{room_id}` · [`booking/routers/rooms.py:22`](../../../../../../booking/routers/rooms.py#L22)
- REST `PATCH /old/rooms/{room_id}` · [`booking/routers/rooms.py:22`](../../../../../../booking/routers/rooms.py#L22)
- REST `POST /api/v1/rooms/` · [`booking/routers/rooms.py:16`](../../../../../../booking/routers/rooms.py#L16)
- REST `POST /old/rooms/` · [`booking/routers/rooms.py:16`](../../../../../../booking/routers/rooms.py#L16)
- REST `PUT /api/v1/rooms/{room_id}` · [`booking/routers/rooms.py:22`](../../../../../../booking/routers/rooms.py#L22)
- REST `PUT /old/rooms/{room_id}` · [`booking/routers/rooms.py:22`](../../../../../../booking/routers/rooms.py#L22)

## Uses

- [Python file `booking/cache.py`](../cache~2epy.md) · exact · import · [`booking/routers/rooms.py:4`](../../../../../../booking/routers/rooms.py#L4)

## Used by

- [FastAPI router `booking/api.py`](../api~2epy.md) · exact · import · [`booking/api.py:4`](../../../../../../booking/api.py#L4)
- [Python file `booking/main.py`](../main~2epy.md) · exact · import · [`booking/main.py:10`](../../../../../../booking/main.py#L10)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__api_T2epy["FastAPI router api.py"]:::outside
  python_app___Aroot__booking__cache_T2epy["Python file cache.py"]:::outside
  python_app___Aroot__booking__main_T2epy["Python file main.py"]:::outside
  python_app___Aroot__booking__routers__rooms_T2epy["FastAPI router rooms.py"]:::this
  python_app___Aroot__booking__api_T2epy --> python_app___Aroot__booking__routers__rooms_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__routers__rooms_T2epy
  python_app___Aroot__booking__routers__rooms_T2epy --> python_app___Aroot__booking__cache_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
