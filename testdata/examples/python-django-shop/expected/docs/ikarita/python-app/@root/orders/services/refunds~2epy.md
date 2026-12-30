---
type: Part
title: "Python file orders/services/refunds.py"
description: "Gives the money of an order back to the customer."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Django project `shop`](../../../@root.md) › [Django app `orders`](../../orders.md) › [folder `orders/services`](../services.md) › Python file `orders/services/refunds.py`

# Python file `orders/services/refunds.py`

- Kind: Python file
- Code: [`orders/services/refunds.py`](../../../../../../orders/services/refunds.py)

## What it does

> Gives the money of an order back to the customer.

## Entry points and pages

None.

## Uses

- [Celery tasks `orders/tasks.py`](../tasks~2epy.md) · exact · import · [`orders/services/refunds.py:5`](../../../../../../orders/services/refunds.py#L5)
- [payment service `Stripe`](../../../../outside-service/service-stripe.md) · exact · package `stripe` · [`orders/services/refunds.py:3`](../../../../../../orders/services/refunds.py#L3)

## Used by

- [Django views `orders/views.py`](../views~2epy.md) · exact · import · [`orders/views.py:4`](../../../../../../orders/views.py#L4)

## Addresses to check

- `/orders/<int:pk>/refund/`

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__orders__services__refunds_T2epy["Python file refunds.py"]:::this
  python_app___Aroot__orders__tasks_T2epy["Celery tasks tasks.py"]:::outside
  python_app___Aroot__orders__views_T2epy["Django views views.py"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  python_app___Aroot__orders__services__refunds_T2epy --> python_app___Aroot__orders__tasks_T2epy
  python_app___Aroot__orders__services__refunds_T2epy --> outside_service__service_stripe
  python_app___Aroot__orders__views_T2epy --> python_app___Aroot__orders__services__refunds_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
