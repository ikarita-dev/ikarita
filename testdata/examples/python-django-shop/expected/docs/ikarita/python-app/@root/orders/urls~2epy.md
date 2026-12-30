---
type: Part
title: "Django URLs orders/urls.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `orders`](../orders.md) › Django URLs `orders/urls.py`

# Django URLs `orders/urls.py`

- Kind: Django URLs
- Code: [`orders/urls.py`](../../../../../orders/urls.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Django views `orders/views.py`](views~2epy.md) · exact · import · [`orders/urls.py:3`](../../../../../orders/urls.py#L3)

Indirect: 7 more parts, through the parts above.

## Used by

- [folder `config`](../config.md) · approximate · 1 relation of a part inside · [`config/urls.py:6`](../../../../../config/urls.py#L6)

## Addresses to check

- `/orders/`, `/orders/<int:pk>/refund/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__orders__urls_T2epy["Django URLs urls.py"]:::this
  python_app___Aroot__orders__views_T2epy["Django views views.py"]
  python_app___Aroot__config["folder config"]:::outside
  python_app___Aroot__orders__urls_T2epy --> python_app___Aroot__orders__views_T2epy
  python_app___Aroot__config -.-> python_app___Aroot__orders__urls_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
