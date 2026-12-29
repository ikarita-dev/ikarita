---
type: Part
title: "folder booking/routers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `booking`](../../@root.md) › [folder `booking`](../booking.md) › folder `booking/routers`

# folder `booking/routers`

- Kind: folder
- Code: [`booking/routers/__init__.py`](../../../../../booking/routers/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:30`](../../../../../booking/routers/rooms.py#L30)
- REST `DELETE /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:30`](../../../../../booking/routers/rooms.py#L30)
- REST `GET /api/v1/rooms` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:10`](../../../../../booking/routers/rooms.py#L10)
- REST `GET /api/v1…/{month}` · [FastAPI router `booking/routers/reports.py`](routers/reports~2epy.md) · [`booking/routers/reports.py:10`](../../../../../booking/routers/reports.py#L10)
- REST `GET /desks` · [FastAPI router `booking/routers/desks.py`](routers/desks~2epy.md) · [`booking/routers/desks.py:9`](../../../../../booking/routers/desks.py#L9)
- REST `GET /desks/{desk_id}` · [FastAPI router `booking/routers/desks.py`](routers/desks~2epy.md) · [`booking/routers/desks.py:14`](../../../../../booking/routers/desks.py#L14)
- REST `GET /old/rooms` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:10`](../../../../../booking/routers/rooms.py#L10)
- REST `GET /…/drafts/{draft_id}` · [FastAPI router `booking/routers/drafts.py`](routers/drafts~2epy.md) · [`booking/routers/drafts.py:8`](../../../../../booking/routers/drafts.py#L8)
- REST `PATCH /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../../booking/routers/rooms.py#L22)
- REST `PATCH /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../../booking/routers/rooms.py#L22)
- REST `POST /api/v1/rooms/` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:16`](../../../../../booking/routers/rooms.py#L16)
- REST `POST /old/rooms/` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:16`](../../../../../booking/routers/rooms.py#L16)
- REST `PUT /api/v1/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../../booking/routers/rooms.py#L22)
- REST `PUT /old/rooms/{room_id}` · [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · [`booking/routers/rooms.py:22`](../../../../../booking/routers/rooms.py#L22)

## Uses

- [Python file `booking/cache.py`](cache~2epy.md) · exact · 1 relation of a part inside · [`booking/routers/rooms.py:4`](../../../../../booking/routers/rooms.py#L4)
- [Python file `booking/config.py`](config~2epy.md) · exact · 1 relation of a part inside · [`booking/routers/reports.py:4`](../../../../../booking/routers/reports.py#L4)

## Used by

- [FastAPI router `booking/api.py`](api~2epy.md) · exact · 2 relations of parts inside · [`booking/api.py:4`](../../../../../booking/api.py#L4)
- [Python file `booking/main.py`](main~2epy.md) · exact · 2 relations of parts inside · [`booking/main.py:10`](../../../../../booking/main.py#L10)

## Addresses to check

- `desks.py`: `/desks`, `/desks/{desk_id}`
- `drafts.py`: `/…/drafts/{draft_id}`
- `reports.py`: `/api/v1…/{month}`
- `rooms.py`: `/api/v1/rooms`, `/api/v1/rooms/`, `/api/v1/rooms/{room_id}`, `/old/rooms`, `/old/rooms/`, `/old/rooms/{room_id}`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__api_T2epy["FastAPI router api.py"]
  python_app___Aroot__booking__cache_T2epy["Python file cache.py"]
  python_app___Aroot__booking__config_T2epy["Python file config.py"]
  python_app___Aroot__booking__main_T2epy["Python file main.py"]
  python_app___Aroot__booking__routers["folder routers"]:::this
  python_app___Aroot__booking__api_T2epy --> python_app___Aroot__booking__routers
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__routers
  python_app___Aroot__booking__routers --> python_app___Aroot__booking__cache_T2epy
  python_app___Aroot__booking__routers --> python_app___Aroot__booking__config_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 4 related parts outside and 6 relations.

```mermaid
flowchart TB
  python_app___Aroot__booking__api_T2epy["FastAPI router api.py"]:::outside
  python_app___Aroot__booking__cache_T2epy["Python file cache.py"]:::outside
  python_app___Aroot__booking__config_T2epy["Python file config.py"]:::outside
  python_app___Aroot__booking__main_T2epy["Python file main.py"]:::outside
  subgraph python_app___Aroot__booking__routers ["folder routers"]
    python_app___Aroot__booking__routers__desks_T2epy["FastAPI router desks.py"]
    python_app___Aroot__booking__routers__drafts_T2epy["FastAPI router drafts.py"]
    python_app___Aroot__booking__routers__reports_T2epy["FastAPI router reports.py"]
    python_app___Aroot__booking__routers__rooms_T2epy["FastAPI router rooms.py"]
  end
  python_app___Aroot__booking__api_T2epy --> python_app___Aroot__booking__routers__reports_T2epy
  python_app___Aroot__booking__api_T2epy --> python_app___Aroot__booking__routers__rooms_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__routers__desks_T2epy
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__routers__rooms_T2epy
  python_app___Aroot__booking__routers__reports_T2epy --> python_app___Aroot__booking__config_T2epy
  python_app___Aroot__booking__routers__rooms_T2epy --> python_app___Aroot__booking__cache_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [FastAPI router `booking/routers/desks.py`](routers/desks~2epy.md) · Lists the desks of a room. · uses 0, used by 1
- [FastAPI router `booking/routers/drafts.py`](routers/drafts~2epy.md) · Tries new answers. · uses 0, used by 0
- [FastAPI router `booking/routers/reports.py`](routers/reports~2epy.md) · Makes the reports of a month. · uses 1, used by 1
- [FastAPI router `booking/routers/rooms.py`](routers/rooms~2epy.md) · Lists the rooms and changes one room. · uses 1, used by 2
