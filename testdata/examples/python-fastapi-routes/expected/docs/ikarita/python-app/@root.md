---
type: Part
title: "FastAPI app booking"
description: "Books rooms and desks."
x-ikarita-format: "1"
---

[Map](../README.md) › FastAPI app `booking`

# FastAPI app `booking`

- Kind: FastAPI app
- Output: website
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `fastapi`, `starlette`, `streamlit`

## What it does

The `description` in `pyproject.toml`: Books rooms and desks.

## Entry points and pages

- REST `DELETE /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:30`](../../../booking/routers/rooms.py#L30)
- REST `DELETE /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:30`](../../../booking/routers/rooms.py#L30)
- REST `GET /` · [Python file `booking/main.py`](@root/booking/main~2epy.md) · [`booking/main.py:27`](../../../booking/main.py#L27)
- REST `GET /admin/bookings` · [Python file `booking/admin.py`](@root/booking/admin~2epy.md) · [`booking/admin.py:8`](../../../booking/admin.py#L8)
- REST `GET /api/v1/rooms` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:10`](../../../booking/routers/rooms.py#L10)
- REST `GET /api/v1…/{month}` · [FastAPI router `booking/routers/reports.py`](@root/booking/routers/reports~2epy.md) · [`booking/routers/reports.py:10`](../../../booking/routers/reports.py#L10)
- REST `GET /desks` · [FastAPI router `booking/routers/desks.py`](@root/booking/routers/desks~2epy.md) · [`booking/routers/desks.py:9`](../../../booking/routers/desks.py#L9)
- REST `GET /desks/{desk_id}` · [FastAPI router `booking/routers/desks.py`](@root/booking/routers/desks~2epy.md) · [`booking/routers/desks.py:14`](../../../booking/routers/desks.py#L14)
- REST `GET /echo` · [Python file `booking/main.py`](@root/booking/main~2epy.md) · [`booking/main.py:32`](../../../booking/main.py#L32)
- REST `GET /health` · [Python file `booking/health.py`](@root/booking/health~2epy.md) · [`booking/health.py:4`](../../../booking/health.py#L4)
- REST `GET /old/rooms` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:10`](../../../booking/routers/rooms.py#L10)
- REST `GET /rooms/{room_id}/page` · [FastAPI router `booking/pages.py`](@root/booking/pages~2epy.md) · [`booking/pages.py:10`](../../../booking/pages.py#L10)
- REST `GET /…/drafts/{draft_id}` · [FastAPI router `booking/routers/drafts.py`](@root/booking/routers/drafts~2epy.md) · [`booking/routers/drafts.py:8`](../../../booking/routers/drafts.py#L8)
- REST `HEAD /health` · [Python file `booking/health.py`](@root/booking/health~2epy.md) · [`booking/health.py:4`](../../../booking/health.py#L4)
- REST `PATCH /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../booking/routers/rooms.py#L22)
- REST `PATCH /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../booking/routers/rooms.py#L22)
- REST `POST /api/v1/rooms/` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:16`](../../../booking/routers/rooms.py#L16)
- REST `POST /echo` · [Python file `booking/main.py`](@root/booking/main~2epy.md) · [`booking/main.py:32`](../../../booking/main.py#L32)
- REST `POST /old/rooms/` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:16`](../../../booking/routers/rooms.py#L16)
- REST `PUT /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../booking/routers/rooms.py#L22)
- REST `PUT /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](@root/booking/routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../booking/routers/rooms.py#L22)
- REST `WS /live/bookings` · [FastAPI router `booking/live.py`](@root/booking/live~2epy.md) · [`booking/live.py:8`](../../../booking/live.py#L8)
- Page `/Rooms` · [Python file `report/pages/1_Rooms.py`](@root/report/pages/1_+r+ooms~2epy.md) · [`report/pages/1_Rooms.py`](../../../report/pages/1_Rooms.py)
- Page `room.html` · [FastAPI router `booking/pages.py`](@root/booking/pages~2epy.md) · [`booking/templates/room.html`](../../../booking/templates/room.html)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot ["FastAPI app booking · website"]
    python_app___Aroot__booking["folder booking"]
    python_app___Aroot__report["folder report"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `booking`](@root/booking.md) · No description yet. · uses 0, used by 0
- [folder `report`](@root/report.md) · No description yet. · uses 0, used by 0
