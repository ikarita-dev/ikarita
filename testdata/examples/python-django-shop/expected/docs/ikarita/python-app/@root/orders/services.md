---
type: Part
title: "folder orders/services"
description: "What a seller can do with an order."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `orders`](../orders.md) › folder `orders/services`

# folder `orders/services`

- Kind: folder
- Code: [`orders/services/__init__.py`](../../../../../orders/services/__init__.py)

## What it does

> What a seller can do with an order.

## Entry points and pages

None.

## Uses

- [Celery tasks `orders/tasks.py`](tasks~2epy.md) · exact · 1 relation of a part inside · [`orders/services/refunds.py:5`](../../../../../orders/services/refunds.py#L5)
- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`orders/services/refunds.py:3`](../../../../../orders/services/refunds.py#L3)

Indirect: 4 more parts, through the parts above.

## Used by

- [Django views `orders/views.py`](views~2epy.md) · exact · 1 relation of a part inside · [`orders/views.py:4`](../../../../../orders/views.py#L4)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `refunds.py`: `/orders/<int:pk>/refund/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__orders__tasks_T2epy["Celery tasks tasks.py"]
  python_app___Aroot__orders__views_T2epy["Django views views.py"]
  python_app___Aroot__orders__services["folder services"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  python_app___Aroot__orders__views_T2epy --> python_app___Aroot__orders__services
  python_app___Aroot__orders__services --> python_app___Aroot__orders__tasks_T2epy
  python_app___Aroot__orders__services --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  python_app___Aroot__orders__tasks_T2epy["Celery tasks tasks.py"]:::outside
  python_app___Aroot__orders__views_T2epy["Django views views.py"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph python_app___Aroot__orders__services ["folder services"]
    python_app___Aroot__orders__services__refunds_T2epy["Python file refunds.py"]
  end
  python_app___Aroot__orders__services__refunds_T2epy --> python_app___Aroot__orders__tasks_T2epy
  python_app___Aroot__orders__services__refunds_T2epy --> outside_service__service_stripe
  python_app___Aroot__orders__views_T2epy --> python_app___Aroot__orders__services__refunds_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `orders/services/refunds.py`](services/refunds~2epy.md) · Gives the money of an order back to the customer. · uses 2, used by 1
