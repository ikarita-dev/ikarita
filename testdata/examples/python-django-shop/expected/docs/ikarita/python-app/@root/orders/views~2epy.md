---
type: Part
title: "Django views orders/views.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `orders`](../orders.md) › Django views `orders/views.py`

# Django views `orders/views.py`

- Kind: Django views
- Code: [`orders/views.py`](../../../../../orders/views.py)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /orders/` · [`orders/views.py:7`](../../../../../orders/views.py#L7)
- REST `ANY /orders/<int:pk>/refund/` · [`orders/views.py:11`](../../../../../orders/views.py#L11)
- Page `orders/list.html` · [`orders/templates/orders/list.html`](../../../../../orders/templates/orders/list.html)

## Uses

- [Django models `orders/models.py`](models~2epy.md) · exact · import · [`orders/views.py:3`](../../../../../orders/views.py#L3)
- [folder `orders/services`](services.md) · exact · 1 relation of a part inside · [`orders/views.py:4`](../../../../../orders/views.py#L4)

Indirect: 5 more parts, through the parts above.

## Used by

- [Django URLs `orders/urls.py`](urls~2epy.md) · exact · import · [`orders/urls.py:3`](../../../../../orders/urls.py#L3)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__orders__models_T2epy["Django models models.py"]
  python_app___Aroot__orders__urls_T2epy["Django URLs urls.py"]
  python_app___Aroot__orders__views_T2epy["Django views views.py"]:::this
  python_app___Aroot__orders__services["folder services"]
  python_app___Aroot__orders__urls_T2epy --> python_app___Aroot__orders__views_T2epy
  python_app___Aroot__orders__views_T2epy --> python_app___Aroot__orders__models_T2epy
  python_app___Aroot__orders__views_T2epy --> python_app___Aroot__orders__services
  classDef this stroke-width:3px
```
