---
type: Part
title: "Django project shop"
description: "Orders and refunds for small sellers."
x-ikarita-format: "1"
---

[Map](../README.md) › Django project `shop`

# Django project `shop`

- Kind: Django project
- Output: website
- Code: [`pyproject.toml`](../../../pyproject.toml)
- Tags: `celery`, `django`, `djangorestframework`, `vite`

## What it does

The `description` in `pyproject.toml`: Orders and refunds for small sellers.

Not on the map: 2 tests, 2 scripts, 2 configuration files.

## Entry points and pages

- REST `ANY /admin/*` · [Django URLs `config/urls.py`](@root/config/urls~2epy.md) · [`config/urls.py:5`](../../../config/urls.py#L5)
- REST `ANY /orders/` · [Django views `orders/views.py`](@root/orders/views~2epy.md) · [`orders/views.py:7`](../../../orders/views.py#L7)
- REST `ANY /orders/<int:pk>/refund/` · [Django views `orders/views.py`](@root/orders/views~2epy.md) · [`orders/views.py:11`](../../../orders/views.py#L11)
- CLI `manage.py close_orders` · [Python file `orders/management/commands/close_orders.py`](@root/orders/management/commands/close_orders~2epy.md) · [`orders/management/commands/close_orders.py:6`](../../../orders/management/commands/close_orders.py#L6)
- Page `orders/list.html` · [Django views `orders/views.py`](@root/orders/views~2epy.md) · [`orders/templates/orders/list.html`](../../../orders/templates/orders/list.html)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `psycopg`, and 2 relations of parts inside · [`pyproject.toml:7`](../../../pyproject.toml#L7)
- [Redis database `Redis`](../data-store/database-redis.md) · exact · package `celery`, and 1 relation of a part inside · [`pyproject.toml:9`](../../../pyproject.toml#L9)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe`, and 1 relation of a part inside · [`pyproject.toml:8`](../../../pyproject.toml#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_redis[("Redis database Redis")]
  python_app___Aroot("Django project shop · website"):::this
  outside_service__service_stripe[/"payment service Stripe"/]
  python_app___Aroot --> data_store__database_postgresql
  python_app___Aroot --> data_store__database_redis
  python_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 3 related parts outside and 7 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph python_app___Aroot ["Django project shop · website"]
    python_app___Aroot__assets["browser code assets"]
    python_app___Aroot__config["folder config"]
    python_app___Aroot__customers["Django app customers"]
    python_app___Aroot__docs["Django app docs"]
    python_app___Aroot__orders["Django app orders"]
    python_app___Aroot__static["static folder static"]
  end
  python_app___Aroot__config -.-> python_app___Aroot__docs
  python_app___Aroot__config -.-> python_app___Aroot__orders
  python_app___Aroot__customers --> data_store__database_postgresql
  python_app___Aroot__orders --> data_store__database_postgresql
  python_app___Aroot__orders --> data_store__database_redis
  python_app___Aroot__orders -.-> python_app___Aroot__customers
  python_app___Aroot__orders --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `assets`](@root/assets.md) · No description yet. · uses 0, used by 0
- [folder `config`](@root/config.md) · No description yet. · uses 2, used by 0
- [static folder `static`](@root/static.md) · Static folder: files `1 .svg`. · uses 0, used by 0

### Row 2

- [Django app `customers`](@root/customers.md) · No description yet. · uses 1, used by 1
- [Django app `docs`](@root/docs.md) · No description yet. · uses 0, used by 1
- [Django app `orders`](@root/orders.md) · No description yet. · uses 4, used by 1
