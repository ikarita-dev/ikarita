---
type: Part
title: "FastAPI router booking/pages.py"
description: "Shows the page of one room."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [FastAPI app `booking`](../../@root.md) › [folder `booking`](../booking.md) › FastAPI router `booking/pages.py`

# FastAPI router `booking/pages.py`

- Kind: FastAPI router
- Code: [`booking/pages.py`](../../../../../booking/pages.py)

## What it does

> Shows the page of one room.

## Entry points and pages

- REST `GET /rooms/{room_id}/page` · [`booking/pages.py:10`](../../../../../booking/pages.py#L10)
- Page `room.html` · [`booking/templates/room.html`](../../../../../booking/templates/room.html)

## Uses

None.

## Used by

- [Python file `booking/main.py`](main~2epy.md) · exact · import · [`booking/main.py:6`](../../../../../booking/main.py#L6)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__booking__main_T2epy["Python file main.py"]
  python_app___Aroot__booking__pages_T2epy["FastAPI router pages.py"]:::this
  python_app___Aroot__booking__main_T2epy --> python_app___Aroot__booking__pages_T2epy
  classDef this stroke-width:3px
```
