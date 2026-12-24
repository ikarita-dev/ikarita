---
type: Part
title: "Django project ferry"
description: "Sells tickets for three ferries."
x-ikarita-format: "1"
---

[Map](../README.md) › Django project `ferry`

# Django project `ferry`

- Kind: Django project
- Output: website
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `django`, `djangorestframework`

## What it does

The `description` in `pyproject.toml`: Sells tickets for three ferries.

Not on the map: 1 configuration file.

## Entry points and pages

- REST `ANY /` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:12`](../../../tickets/views.py#L12)
- REST `ANY /accounts/*` · [Django URLs `ferry/urls.py`](@root/ferry/urls~2epy.md) · [`ferry/urls.py:15`](../../../ferry/urls.py#L15)
- REST `ANY /admin/*` · [Django URLs `ferry/urls.py`](@root/ferry/urls~2epy.md) · [`ferry/urls.py:14`](../../../ferry/urls.py#L14)
- REST `ANY /tickets/<code>/` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:20`](../../../tickets/views.py#L20)
- REST `ANY /…` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:16`](../../../tickets/views.py#L16)
- REST `DELETE /api/boats/{slug}/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:9`](../../../boats/api.py#L9)
- REST `GET /<language>/tickets/` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:31`](../../../tickets/views.py#L31)
- REST `GET /<language>/tickets/<int:pk>/` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:35`](../../../tickets/views.py#L35)
- REST `GET /<language>/tickets/buy/` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:42`](../../../tickets/views.py#L42)
- REST `GET /about/` · [Django URLs `ferry/urls.py`](@root/ferry/urls~2epy.md) · [`ferry/urls.py:18`](../../../ferry/urls.py#L18)
- REST `GET /api/boats/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:9`](../../../boats/api.py#L9)
- REST `GET /api/boats/free/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:18`](../../../boats/api.py#L18)
- REST `GET /api/boats/{slug}/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:9`](../../../boats/api.py#L9)
- REST `GET /api/harbours/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:29`](../../../boats/api.py#L29)
- REST `GET /api/harbours/{pk}/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:29`](../../../boats/api.py#L29)
- REST `GET /api/trips/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:22`](../../../boats/api.py#L22)
- REST `GET /boats/<slug:name>/` · [Django views `boats/views.py`](@root/boats/views~2epy.md) · [`boats/views.py:6`](../../../boats/views.py#L6)
- REST `PATCH /api/boats/{slug}/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:9`](../../../boats/api.py#L9)
- REST `PATCH /boats/<slug:name>/` · [Django views `boats/views.py`](@root/boats/views~2epy.md) · [`boats/views.py:6`](../../../boats/views.py#L6)
- REST `POST /<language>/tickets/<int:pk>/` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:35`](../../../tickets/views.py#L35)
- REST `POST /<language>/tickets/<int:pk>/cancel/` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:26`](../../../tickets/views.py#L26)
- REST `POST /<language>/tickets/buy/` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/views.py:45`](../../../tickets/views.py#L45)
- REST `POST /api/boats/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:9`](../../../boats/api.py#L9)
- REST `POST /api/boats/{slug}/to-dock/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:14`](../../../boats/api.py#L14)
- REST `POST /api/trips/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:25`](../../../boats/api.py#L25)
- REST `PUT /api/boats/{slug}/` · [Python file `boats/api.py`](@root/boats/api~2epy.md) · [`boats/api.py:9`](../../../boats/api.py#L9)
- Page `about.html` · [Django URLs `ferry/urls.py`](@root/ferry/urls~2epy.md) · [`templates/about.html`](../../../templates/about.html)
- Page `tickets/bought.html` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/templates/tickets/bought.html`](../../../tickets/templates/tickets/bought.html)
- Page `tickets/buy.html` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/templates/tickets/buy.html`](../../../tickets/templates/tickets/buy.html)
- Page `tickets/cancelled.html` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/templates/tickets/cancelled.html`](../../../tickets/templates/tickets/cancelled.html)
- Page `tickets/cancelled.txt` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/templates/tickets/cancelled.txt`](../../../tickets/templates/tickets/cancelled.txt)
- Page `tickets/edit.html` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/templates/tickets/edit.html`](../../../tickets/templates/tickets/edit.html)
- Page `tickets/home.html` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/templates/tickets/home.html`](../../../tickets/templates/tickets/home.html)
- Page `tickets/ticket_list.html` · [Django views `tickets/views.py`](@root/tickets/views~2epy.md) · [`tickets/templates/tickets/ticket_list.html`](../../../tickets/templates/tickets/ticket_list.html)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph python_app___Aroot ["Django project ferry · website"]
    python_app___Aroot__boats["Django app boats"]
    python_app___Aroot__ferry["folder ferry"]
    python_app___Aroot__tickets["Django app tickets"]
  end
  python_app___Aroot__ferry --> python_app___Aroot__boats
  python_app___Aroot__ferry --> python_app___Aroot__tickets
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `ferry`](@root/ferry.md) · No description yet. · uses 2, used by 0

### Row 2

- [Django app `boats`](@root/boats.md) · No description yet. · uses 0, used by 1
- [Django app `tickets`](@root/tickets.md) · No description yet. · uses 0, used by 1
