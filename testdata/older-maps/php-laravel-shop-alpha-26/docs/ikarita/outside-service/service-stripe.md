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
- Code: [`composer.json:9`](../../../composer.json#L9)

## Used for

`shop › app › Services › Billing ›`

- [PHP file `app/Services/Billing/StripeGateway.php`](../php-app/@root/app/+s+ervices/+b+illing/+s+tripe+g+ateway~2ephp.md): Text of this part for the test. Package `stripe/stripe-php`.

## What it does

- Package: `stripe/stripe-php ^17.0 in composer.json`
- Variable with its name: `STRIPE_SECRET`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `shop`](../php-app/@root.md) · exact · package `stripe/stripe-php`, and 1 relation of a part inside · [`composer.json:9`](../../../composer.json#L9)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Laravel app shop · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  php_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```
