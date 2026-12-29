---
type: Part
title: "Python file booking/cache.py"
description: "Keeps the answers of slow questions."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `booking`](../../@root.md) › [folder `booking`](../booking.md) › Python file `booking/cache.py`

# Python file `booking/cache.py`

- Kind: Python file
- Code: [`booking/cache.py`](../../../../../booking/cache.py)

## What it does

> Keeps the answers of slow questions.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `booking/routers`](routers.md) · exact · 1 relation of a part inside · [`booking/routers/rooms.py:4`](../../../../../booking/routers/rooms.py#L4)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/api/v1/rooms`, `/old/rooms`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__cache_T2epy["Python file cache.py"]:::this
  python_app___Aroot__booking__routers["folder routers"]
  python_app___Aroot__booking__routers --> python_app___Aroot__booking__cache_T2epy
  classDef this stroke-width:3px
```
