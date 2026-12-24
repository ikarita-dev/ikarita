---
type: Part
title: "payment service Stripe"
description: "Payment service."
x-ikarita-format: "1"
---

[Map](../README.md) › payment service `Stripe`

# payment service `Stripe`

- Kind: payment service
- Role: outside service
- Code: [`pyproject.toml:8`](../../../pyproject.toml#L8)

## Used for

`shop › orders › services ›`

- [Python file `orders/services/refunds.py`](../python-app/@root/orders/services/refunds~2epy.md): Gives the money of an order back to the customer. Package `stripe`.

## What it does

- Package: `stripe >=17 in pyproject.toml`
- Variable with its name: `STRIPE_SECRET_KEY`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Django project `shop`](../python-app/@root.md) · exact · package `stripe`, and 1 relation of a part inside · [`pyproject.toml:8`](../../../pyproject.toml#L8)

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot("Django project shop · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  python_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```
