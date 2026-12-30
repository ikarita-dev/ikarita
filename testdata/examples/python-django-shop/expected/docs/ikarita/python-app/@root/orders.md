---
type: Part
title: "Django app orders"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Django project `shop`](../@root.md) › Django app `orders`

# Django app `orders`

- Kind: Django app
- Code: [`orders/__init__.py`](../../../../orders/__init__.py)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /orders/` · [Django views `orders/views.py`](orders/views~2epy.md) · [`orders/views.py:7`](../../../../orders/views.py#L7)
- REST `ANY /orders/<int:pk>/refund/` · [Django views `orders/views.py`](orders/views~2epy.md) · [`orders/views.py:11`](../../../../orders/views.py#L11)
- CLI `manage.py close_orders` · [Python file `orders/management/commands/close_orders.py`](orders/management/commands/close_orders~2epy.md) · [`orders/management/commands/close_orders.py:6`](../../../../orders/management/commands/close_orders.py#L6)
- Page `orders/list.html` · [Django views `orders/views.py`](orders/views~2epy.md) · [`orders/templates/orders/list.html`](../../../../orders/templates/orders/list.html)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`orders/models.py:4`](../../../../orders/models.py#L4)
- [Redis database `Redis`](../../data-store/database-redis.md) · exact · 1 relation of a part inside · [`orders/tasks.py:1`](../../../../orders/tasks.py#L1)
- [Django app `customers`](customers.md) · approximate · 1 relation of a part inside · [`orders/models.py:10`](../../../../orders/models.py#L10)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`orders/services/refunds.py:3`](../../../../orders/services/refunds.py#L3)

## Used by

- [folder `config`](config.md) · approximate · 1 relation of a part inside · [`config/urls.py:6`](../../../../config/urls.py#L6)

## Addresses to check

- `urls.py`: `/orders/`, `/orders/<int:pk>/refund/`
- `views.py`: `/orders/`, `/orders/<int:pk>/refund/`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  data_store__database_redis[("Redis database Redis")]:::outside
  python_app___Aroot__config["folder config"]
  python_app___Aroot__customers["Django app customers"]
  python_app___Aroot__orders["Django app orders"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  python_app___Aroot__config -.-> python_app___Aroot__orders
  python_app___Aroot__orders --> data_store__database_postgresql
  python_app___Aroot__orders --> data_store__database_redis
  python_app___Aroot__orders -.-> python_app___Aroot__customers
  python_app___Aroot__orders --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 10 parts inside, 5 related parts outside and 13 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django admin `orders/admin.py`](orders/admin~2epy.md) · No description yet. · uses 1, used by 0
- [Python file `orders/apps.py`](orders/apps~2epy.md) · No description yet. · uses 0, used by 0
- [API serializers `orders/serializers.py`](orders/serializers~2epy.md) · The JSON form of an order. · uses 1, used by 0
- [Django URLs `orders/urls.py`](orders/urls~2epy.md) · No description yet. · uses 1, used by 1
- [folder `orders/management`](orders/management.md) · No description yet. · uses 1, used by 0
- [static folder `orders/static`](orders/static.md) · Static folder: files `1 .css`. · uses 0, used by 0

### Row 2

- [Django views `orders/views.py`](orders/views~2epy.md) · No description yet. · uses 2, used by 1
- [folder `orders/services`](orders/services.md) · What a seller can do with an order. · uses 2, used by 1

### Row 3

- [Django models `orders/models.py`](orders/models~2epy.md) · The orders of a seller, with their lines. · uses 2, used by 5
- [Celery tasks `orders/tasks.py`](orders/tasks~2epy.md) · No description yet. · uses 2, used by 1
