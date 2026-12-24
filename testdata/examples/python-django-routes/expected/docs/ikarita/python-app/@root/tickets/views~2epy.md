---
type: Part
title: "Django views tickets/views.py"
description: "Shows, sells and cancels the tickets."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `ferry`](../../@root.md) › [Django app `tickets`](../tickets.md) › Django views `tickets/views.py`

# Django views `tickets/views.py`

- Kind: Django views
- Code: [`tickets/views.py`](../../../../../tickets/views.py)

## What it does

> Shows, sells and cancels the tickets.

## Entry points and pages

- REST `ANY /` · [`tickets/views.py:12`](../../../../../tickets/views.py#L12)
- REST `ANY /tickets/<code>/` · [`tickets/views.py:20`](../../../../../tickets/views.py#L20)
- REST `ANY /…` · [`tickets/views.py:16`](../../../../../tickets/views.py#L16)
- REST `GET /<language>/tickets/` · [`tickets/views.py:31`](../../../../../tickets/views.py#L31)
- REST `GET /<language>/tickets/<int:pk>/` · [`tickets/views.py:35`](../../../../../tickets/views.py#L35)
- REST `GET /<language>/tickets/buy/` · [`tickets/views.py:42`](../../../../../tickets/views.py#L42)
- REST `POST /<language>/tickets/<int:pk>/` · [`tickets/views.py:35`](../../../../../tickets/views.py#L35)
- REST `POST /<language>/tickets/<int:pk>/cancel/` · [`tickets/views.py:26`](../../../../../tickets/views.py#L26)
- REST `POST /<language>/tickets/buy/` · [`tickets/views.py:45`](../../../../../tickets/views.py#L45)
- Page `tickets/bought.html` · [`tickets/templates/tickets/bought.html`](../../../../../tickets/templates/tickets/bought.html)
- Page `tickets/buy.html` · [`tickets/templates/tickets/buy.html`](../../../../../tickets/templates/tickets/buy.html)
- Page `tickets/cancelled.html` · [`tickets/templates/tickets/cancelled.html`](../../../../../tickets/templates/tickets/cancelled.html)
- Page `tickets/cancelled.txt` · [`tickets/templates/tickets/cancelled.txt`](../../../../../tickets/templates/tickets/cancelled.txt)
- Page `tickets/edit.html` · [`tickets/templates/tickets/edit.html`](../../../../../tickets/templates/tickets/edit.html)
- Page `tickets/home.html` · [`tickets/templates/tickets/home.html`](../../../../../tickets/templates/tickets/home.html)
- Page `tickets/ticket_list.html` · [`tickets/templates/tickets/ticket_list.html`](../../../../../tickets/templates/tickets/ticket_list.html)

## Uses

- [Django models `tickets/models.py`](models~2epy.md) · exact · import · [`tickets/views.py:9`](../../../../../tickets/views.py#L9)

## Used by

- [Django URLs `tickets/urls.py`](urls~2epy.md) · exact · import · [`tickets/urls.py:6`](../../../../../tickets/urls.py#L6)
- [folder `ferry`](../ferry.md) · exact · 1 relation of a part inside · [`ferry/urls.py:10`](../../../../../ferry/urls.py#L10)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__tickets__models_T2epy["Django models models.py"]
  python_app___Aroot__tickets__urls_T2epy["Django URLs urls.py"]
  python_app___Aroot__tickets__views_T2epy["Django views views.py"]:::this
  python_app___Aroot__ferry["folder ferry"]:::outside
  python_app___Aroot__tickets__urls_T2epy --> python_app___Aroot__tickets__views_T2epy
  python_app___Aroot__tickets__views_T2epy --> python_app___Aroot__tickets__models_T2epy
  python_app___Aroot__ferry --> python_app___Aroot__tickets__views_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
