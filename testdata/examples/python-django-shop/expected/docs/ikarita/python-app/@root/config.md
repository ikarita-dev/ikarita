---
type: Part
title: "folder config"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `shop`](../@root.md) › folder `config`

# folder `config`

- Kind: folder
- Code: [`config/__init__.py`](../../../../config/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /admin/*` · [Django URLs `config/urls.py`](config/urls~2epy.md) · [`config/urls.py:5`](../../../../config/urls.py#L5)

## Uses

- [Django app `docs`](docs.md) · approximate · 1 relation of a part inside · [`config/urls.py:7`](../../../../config/urls.py#L7)
- [Django app `orders`](orders.md) · approximate · 1 relation of a part inside · [`config/urls.py:6`](../../../../config/urls.py#L6)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Addresses to check

- `urls.py`: `/admin/*`, `/orders/`, `/orders/<int:pk>/refund/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__config["folder config"]:::this
  python_app___Aroot__docs["Django app docs"]
  python_app___Aroot__orders["Django app orders"]
  python_app___Aroot__config -.-> python_app___Aroot__docs
  python_app___Aroot__config -.-> python_app___Aroot__orders
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  python_app___Aroot__docs["Django app docs"]:::outside
  python_app___Aroot__orders["Django app orders"]:::outside
  subgraph python_app___Aroot__config ["folder config"]
    python_app___Aroot__config__middleware_T2epy["Django middleware middleware.py"]
    python_app___Aroot__config__urls_T2epy["Django URLs urls.py"]
    python_app___Aroot__config__settings["Django settings settings"]
  end
  python_app___Aroot__config__urls_T2epy -.-> python_app___Aroot__docs
  python_app___Aroot__config__urls_T2epy -.-> python_app___Aroot__orders
  python_app___Aroot__config__settings -.-> python_app___Aroot__config__middleware_T2epy
  python_app___Aroot__config__settings -.-> python_app___Aroot__config__urls_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django settings `config/settings`](config/settings.md) · No description yet. · uses 2, used by 0

### Row 2

- [Django middleware `config/middleware.py`](config/middleware~2epy.md) · Puts the seller of the address on each request. · uses 0, used by 1
- [Django URLs `config/urls.py`](config/urls~2epy.md) · No description yet. · uses 2, used by 1
