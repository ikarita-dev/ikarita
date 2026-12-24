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
- Code: [`desk/src/Pay.php:16`](../../../desk/src/Pay.php#L16)

## Used for

`desk › src ›`

- [PHP file `desk/src/Pay.php`](../php-app/desk/src/+p+ay~2ephp.md): Asks the bank if a trip is paid. Address `api.stripe.com`.

## What it does

- Host: `api.stripe.com`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.
- Whether the code calls this address in production. The map found the address as a text in the code.

## Uses

None.

## Used by

- [Symfony app `desk`](../php-app/desk.md) · approximate · 1 relation of a part inside · [`desk/src/Pay.php:16`](../../../desk/src/Pay.php#L16)

## Neighbours

```mermaid
flowchart TB
  php_app__desk("Symfony app desk · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  php_app__desk -.-> outside_service__service_stripe
  classDef this stroke-width:3px
```
