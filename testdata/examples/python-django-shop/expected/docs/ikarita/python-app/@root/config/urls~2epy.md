---
type: Part
title: "Django URLs config/urls.py"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [folder `config`](../config.md) › Django URLs `config/urls.py`

# Django URLs `config/urls.py`

- Kind: Django URLs
- Code: [`config/urls.py`](../../../../../config/urls.py)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /admin/*` · [`config/urls.py:5`](../../../../../config/urls.py#L5)

## Uses

- [Django app `docs`](../docs.md) · approximate · 1 relation of a part inside · [`config/urls.py:7`](../../../../../config/urls.py#L7)
- [Django app `orders`](../orders.md) · approximate · 1 relation of a part inside · [`config/urls.py:6`](../../../../../config/urls.py#L6)

## Used by

- [Django settings `config/settings`](settings.md) · approximate · 1 relation of a part inside · [`config/settings/base.py:22`](../../../../../config/settings/base.py#L22)

## Addresses to check

- `/admin/*`, `/orders/`, `/orders/<int:pk>/refund/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__config__urls_T2epy["Django URLs urls.py"]:::this
  python_app___Aroot__config__settings["Django settings settings"]
  python_app___Aroot__docs["Django app docs"]:::outside
  python_app___Aroot__orders["Django app orders"]:::outside
  python_app___Aroot__config__urls_T2epy -.-> python_app___Aroot__docs
  python_app___Aroot__config__urls_T2epy -.-> python_app___Aroot__orders
  python_app___Aroot__config__settings -.-> python_app___Aroot__config__urls_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
