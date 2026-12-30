---
type: Part
title: "Django app boats"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `ferry`](../@root.md) › Django app `boats`

# Django app `boats`

- Kind: Django app
- Code: [`boats/__init__.py`](../../../../boats/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /api/boats/{slug}/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:9`](../../../../boats/api.py#L9)
- REST `GET /api/boats/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:9`](../../../../boats/api.py#L9)
- REST `GET /api/boats/free/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:18`](../../../../boats/api.py#L18)
- REST `GET /api/boats/{slug}/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:9`](../../../../boats/api.py#L9)
- REST `GET /api/harbours/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:29`](../../../../boats/api.py#L29)
- REST `GET /api/harbours/{pk}/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:29`](../../../../boats/api.py#L29)
- REST `GET /api/trips/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:22`](../../../../boats/api.py#L22)
- REST `GET /boats/<slug:name>/` · [Django views `boats/views.py`](boats/views~2epy.md) · [`boats/views.py:6`](../../../../boats/views.py#L6)
- REST `PATCH /api/boats/{slug}/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:9`](../../../../boats/api.py#L9)
- REST `PATCH /boats/<slug:name>/` · [Django views `boats/views.py`](boats/views~2epy.md) · [`boats/views.py:6`](../../../../boats/views.py#L6)
- REST `POST /api/boats/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:9`](../../../../boats/api.py#L9)
- REST `POST /api/boats/{slug}/to-dock/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:14`](../../../../boats/api.py#L14)
- REST `POST /api/trips/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:25`](../../../../boats/api.py#L25)
- REST `PUT /api/boats/{slug}/` · [Python file `boats/api.py`](boats/api~2epy.md) · [`boats/api.py:9`](../../../../boats/api.py#L9)

## Uses

None.

## Used by

- [folder `ferry`](ferry.md) · exact · 2 relations of parts inside · [`ferry/urls.py:9`](../../../../ferry/urls.py#L9)

## Addresses to check

- `api.py`: `/api/boats/`, `/api/boats/free/`, `/api/boats/{slug}/`, `/api/boats/{slug}/to-dock/`, `/api/harbours/`, `/api/harbours/{pk}/`, `/api/trips/`
- `models.py`: `/api/boats/{slug}/`
- `urls.py`: `/boats/<slug:name>/`
- `views.py`: `/boats/<slug:name>/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__boats["Django app boats"]:::this
  python_app___Aroot__ferry["folder ferry"]
  python_app___Aroot__ferry --> python_app___Aroot__boats
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  python_app___Aroot__ferry["folder ferry"]:::outside
  subgraph python_app___Aroot__boats ["Django app boats"]
    python_app___Aroot__boats__api_T2epy["Python file api.py"]
    python_app___Aroot__boats__models_T2epy["Django models models.py"]
    python_app___Aroot__boats__urls_T2epy["Django URLs urls.py"]
    python_app___Aroot__boats__views_T2epy["Django views views.py"]
  end
  python_app___Aroot__boats__api_T2epy --> python_app___Aroot__boats__models_T2epy
  python_app___Aroot__boats__urls_T2epy --> python_app___Aroot__boats__views_T2epy
  python_app___Aroot__ferry --> python_app___Aroot__boats__api_T2epy
  python_app___Aroot__ferry --> python_app___Aroot__boats__urls_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `boats/api.py`](boats/api~2epy.md) · The API of the boats and the trips. · uses 1, used by 1
- [Django URLs `boats/urls.py`](boats/urls~2epy.md) · The addresses of the boats. · uses 1, used by 1

### Row 2

- [Django models `boats/models.py`](boats/models~2epy.md) · The boats and their trips. · uses 0, used by 1
- [Django views `boats/views.py`](boats/views~2epy.md) · Shows one boat. · uses 0, used by 1
