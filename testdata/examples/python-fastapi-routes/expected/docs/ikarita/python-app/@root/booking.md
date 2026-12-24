---
type: Part
title: "folder booking"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [FastAPI app `booking`](../@root.md) › folder `booking`

# folder `booking`

- Kind: folder
- Code: [`booking/__init__.py`](../../../../booking/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:30`](../../../../booking/routers/rooms.py#L30)
- REST `DELETE /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:30`](../../../../booking/routers/rooms.py#L30)
- REST `GET /` · [Python file `booking/main.py`](booking/main~2epy.md) · [`booking/main.py:27`](../../../../booking/main.py#L27)
- REST `GET /admin/bookings` · [Python file `booking/admin.py`](booking/admin~2epy.md) · [`booking/admin.py:8`](../../../../booking/admin.py#L8)
- REST `GET /api/v1/rooms` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:10`](../../../../booking/routers/rooms.py#L10)
- REST `GET /api/v1…/{month}` · [FastAPI router `booking/routers/reports.py`](booking/routers/reports~2epy.md) · [`booking/routers/reports.py:10`](../../../../booking/routers/reports.py#L10)
- REST `GET /desks` · [FastAPI router `booking/routers/desks.py`](booking/routers/desks~2epy.md) · [`booking/routers/desks.py:9`](../../../../booking/routers/desks.py#L9)
- REST `GET /desks/{desk_id}` · [FastAPI router `booking/routers/desks.py`](booking/routers/desks~2epy.md) · [`booking/routers/desks.py:14`](../../../../booking/routers/desks.py#L14)
- REST `GET /echo` · [Python file `booking/main.py`](booking/main~2epy.md) · [`booking/main.py:32`](../../../../booking/main.py#L32)
- REST `GET /health` · [Python file `booking/health.py`](booking/health~2epy.md) · [`booking/health.py:4`](../../../../booking/health.py#L4)
- REST `GET /old/rooms` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:10`](../../../../booking/routers/rooms.py#L10)
- REST `GET /…/drafts/{draft_id}` · [FastAPI router `booking/routers/drafts.py`](booking/routers/drafts~2epy.md) · [`booking/routers/drafts.py:8`](../../../../booking/routers/drafts.py#L8)
- REST `HEAD /health` · [Python file `booking/health.py`](booking/health~2epy.md) · [`booking/health.py:4`](../../../../booking/health.py#L4)
- REST `PATCH /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../booking/routers/rooms.py#L22)
- REST `PATCH /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../booking/routers/rooms.py#L22)
- REST `POST /api/v1/rooms/` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:16`](../../../../booking/routers/rooms.py#L16)
- REST `POST /echo` · [Python file `booking/main.py`](booking/main~2epy.md) · [`booking/main.py:32`](../../../../booking/main.py#L32)
- REST `POST /old/rooms/` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:16`](../../../../booking/routers/rooms.py#L16)
- REST `PUT /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../booking/routers/rooms.py#L22)
- REST `PUT /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../booking/routers/rooms.py#L22)
- REST `WS /live/bookings` · [FastAPI router `booking/live.py`](booking/live~2epy.md) · [`booking/live.py:8`](../../../../booking/live.py#L8)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 8 parts inside, 0 related parts outside and 9 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot__booking ["folder booking"]
    python_app___Aroot__booking__admin_T2epy["Python file admin.py"]
    python_app___Aroot__booking__api_T2epy["FastAPI router api.py"]
    python_app___Aroot__booking__cache_T2epy["Python file cache.py"]
    python_app___Aroot__booking__config_T2epy["Python file config.py"]
    python_app___Aroot__booking__health_T2epy["Python file health.py"]
    python_app___Aroot__booking__live_T2epy["FastAPI router live.py"]
    python_app___Aroot__booking__main_T2epy["Python file main.py"]
    python_app___Aroot__booking__routers["folder routers"]
  end
  python_app___Aroot__booking__api_T2epy --> python_app___Aroot__booking__routers
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__admin_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__api_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__config_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__health_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__live_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__routers
  python_app___Aroot__booking__routers --> python_app___Aroot__booking__cache_T2epy
  python_app___Aroot__booking__routers --> python_app___Aroot__booking__config_T2epy
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `booking/main.py`](booking/main~2epy.md) · Starts the app and puts each router in its place. · uses 6, used by 0

### Row 2

- [FastAPI router `booking/api.py`](booking/api~2epy.md) · Collects the routers of the first version of the API. · uses 1, used by 1

### Row 3

- [Python file `booking/admin.py`](booking/admin~2epy.md) · The app of the staff, below /admin. · uses 0, used by 1
- [Python file `booking/cache.py`](booking/cache~2epy.md) · Keeps the answers of slow questions. · uses 0, used by 1
- [Python file `booking/config.py`](booking/config~2epy.md) · Reads the settings of the app from the environment. · uses 0, used by 2
- [Python file `booking/health.py`](booking/health~2epy.md) · Says if the app answers. · uses 0, used by 1
- [FastAPI router `booking/live.py`](booking/live~2epy.md) · Sends each new booking to the open pages. · uses 0, used by 1
- [folder `booking/routers`](booking/routers.md) · No description yet. · uses 2, used by 2
