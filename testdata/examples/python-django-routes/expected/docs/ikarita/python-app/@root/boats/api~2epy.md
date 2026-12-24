---
type: Part
title: "Python file boats/api.py"
description: "The API of the boats and the trips."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `ferry`](../../@root.md) › [Django app `boats`](../boats.md) › Python file `boats/api.py`

# Python file `boats/api.py`

- Kind: Python file
- Code: [`boats/api.py`](../../../../../boats/api.py)

## What it does

> The API of the boats and the trips.

## Entry points and pages

- REST `DELETE /api/boats/{slug}/` · [`boats/api.py:9`](../../../../../boats/api.py#L9)
- REST `GET /api/boats/` · [`boats/api.py:9`](../../../../../boats/api.py#L9)
- REST `GET /api/boats/free/` · [`boats/api.py:18`](../../../../../boats/api.py#L18)
- REST `GET /api/boats/{slug}/` · [`boats/api.py:9`](../../../../../boats/api.py#L9)
- REST `GET /api/harbours/` · [`boats/api.py:29`](../../../../../boats/api.py#L29)
- REST `GET /api/harbours/{pk}/` · [`boats/api.py:29`](../../../../../boats/api.py#L29)
- REST `GET /api/trips/` · [`boats/api.py:22`](../../../../../boats/api.py#L22)
- REST `PATCH /api/boats/{slug}/` · [`boats/api.py:9`](../../../../../boats/api.py#L9)
- REST `POST /api/boats/` · [`boats/api.py:9`](../../../../../boats/api.py#L9)
- REST `POST /api/boats/{slug}/to-dock/` · [`boats/api.py:14`](../../../../../boats/api.py#L14)
- REST `POST /api/trips/` · [`boats/api.py:25`](../../../../../boats/api.py#L25)
- REST `PUT /api/boats/{slug}/` · [`boats/api.py:9`](../../../../../boats/api.py#L9)

## Uses

- [Django models `boats/models.py`](models~2epy.md) · exact · import · [`boats/api.py:6`](../../../../../boats/api.py#L6)

## Used by

- [folder `ferry`](../ferry.md) · exact · 1 relation of a part inside · [`ferry/urls.py:9`](../../../../../ferry/urls.py#L9)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__boats__api_T2epy["Python file api.py"]:::this
  python_app___Aroot__boats__models_T2epy["Django models models.py"]
  python_app___Aroot__ferry["folder ferry"]:::outside
  python_app___Aroot__boats__api_T2epy --> python_app___Aroot__boats__models_T2epy
  python_app___Aroot__ferry --> python_app___Aroot__boats__api_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
