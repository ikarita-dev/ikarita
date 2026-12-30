---
type: Part
title: "Django URLs tickets/urls.py"
description: "The addresses of the tickets."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `ferry`](../../@root.md) › [Django app `tickets`](../tickets.md) › Django URLs `tickets/urls.py`

# Django URLs `tickets/urls.py`

- Kind: Django URLs
- Code: [`tickets/urls.py`](../../../../../tickets/urls.py)

## What it does

> The addresses of the tickets.

## Entry points and pages

None.

## Uses

- [Django views `tickets/views.py`](views~2epy.md) · exact · import · [`tickets/urls.py:6`](../../../../../tickets/urls.py#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `ferry`](../ferry.md) · approximate · 1 relation of a part inside · [`ferry/urls.py:25`](../../../../../ferry/urls.py#L25)

## Addresses to check

- `/<language>/tickets/`, `/<language>/tickets/<int:pk>/`, `/<language>/tickets/<int:pk>/cancel/`, `/<language>/tickets/buy/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__tickets__urls_T2epy["Django URLs urls.py"]:::this
  python_app___Aroot__tickets__views_T2epy["Django views views.py"]
  python_app___Aroot__ferry["folder ferry"]:::outside
  python_app___Aroot__tickets__urls_T2epy --> python_app___Aroot__tickets__views_T2epy
  python_app___Aroot__ferry -.-> python_app___Aroot__tickets__urls_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
