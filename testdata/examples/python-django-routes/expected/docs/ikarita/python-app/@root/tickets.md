---
type: Part
title: "Django app tickets"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `ferry`](../@root.md) › Django app `tickets`

# Django app `tickets`

- Kind: Django app
- Code: [`tickets/__init__.py`](../../../../tickets/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:12`](../../../../tickets/views.py#L12)
- REST `ANY /tickets/<code>/` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:20`](../../../../tickets/views.py#L20)
- REST `ANY /…` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:16`](../../../../tickets/views.py#L16)
- REST `GET /<language>/tickets/` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:31`](../../../../tickets/views.py#L31)
- REST `GET /<language>/tickets/<int:pk>/` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:35`](../../../../tickets/views.py#L35)
- REST `GET /<language>/tickets/buy/` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:42`](../../../../tickets/views.py#L42)
- REST `POST /<language>/tickets/<int:pk>/` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:35`](../../../../tickets/views.py#L35)
- REST `POST /<language>/tickets/<int:pk>/cancel/` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:26`](../../../../tickets/views.py#L26)
- REST `POST /<language>/tickets/buy/` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/views.py:45`](../../../../tickets/views.py#L45)
- Page `tickets/bought.html` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/templates/tickets/bought.html`](../../../../tickets/templates/tickets/bought.html)
- Page `tickets/buy.html` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/templates/tickets/buy.html`](../../../../tickets/templates/tickets/buy.html)
- Page `tickets/cancelled.html` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/templates/tickets/cancelled.html`](../../../../tickets/templates/tickets/cancelled.html)
- Page `tickets/cancelled.txt` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/templates/tickets/cancelled.txt`](../../../../tickets/templates/tickets/cancelled.txt)
- Page `tickets/edit.html` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/templates/tickets/edit.html`](../../../../tickets/templates/tickets/edit.html)
- Page `tickets/home.html` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/templates/tickets/home.html`](../../../../tickets/templates/tickets/home.html)
- Page `tickets/ticket_list.html` · [Django views `tickets/views.py`](tickets/views~2epy.md) · [`tickets/templates/tickets/ticket_list.html`](../../../../tickets/templates/tickets/ticket_list.html)

## Uses

None.

## Used by

- [folder `ferry`](ferry.md) · exact · 2 relations of parts inside · [`ferry/urls.py:25`](../../../../ferry/urls.py#L25)

## Addresses to check

- `urls.py`: `/<language>/tickets/`, `/<language>/tickets/<int:pk>/`, `/<language>/tickets/<int:pk>/cancel/`, `/<language>/tickets/buy/`
- `views.py`: `/`, `/<language>/tickets/`, `/<language>/tickets/<int:pk>/`, `/<language>/tickets/<int:pk>/cancel/`, `/<language>/tickets/buy/`, `/tickets/<code>/`, `/…`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__ferry["folder ferry"]
  python_app___Aroot__tickets["Django app tickets"]:::this
  python_app___Aroot__ferry --> python_app___Aroot__tickets
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  python_app___Aroot__ferry["folder ferry"]:::outside
  subgraph python_app___Aroot__tickets ["Django app tickets"]
    python_app___Aroot__tickets__models_T2epy["Django models models.py"]
    python_app___Aroot__tickets__urls_T2epy["Django URLs urls.py"]
    python_app___Aroot__tickets__views_T2epy["Django views views.py"]
  end
  python_app___Aroot__tickets__urls_T2epy --> python_app___Aroot__tickets__views_T2epy
  python_app___Aroot__tickets__views_T2epy --> python_app___Aroot__tickets__models_T2epy
  python_app___Aroot__ferry -.-> python_app___Aroot__tickets__urls_T2epy
  python_app___Aroot__ferry --> python_app___Aroot__tickets__views_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django URLs `tickets/urls.py`](tickets/urls~2epy.md) · The addresses of the tickets. · uses 1, used by 1

### Row 2

- [Django models `tickets/models.py`](tickets/models~2epy.md) · The tickets. · uses 0, used by 1
- [Django views `tickets/views.py`](tickets/views~2epy.md) · Shows, sells and cancels the tickets. · uses 1, used by 2
