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
- Code: [`chosen/composer.json:7`](../../../chosen/composer.json#L7)

## Used for

`chosen › app ›`

- [PHP file `chosen/app/Pay.php`](../php-app/chosen/app/+p+ay~2ephp.md): Takes the money with Stripe, which the package cashier brings. Package `laravel/cashier`.

## What it does

- Package: `laravel/cashier ^16.0 in chosen/composer.json`
- Variable with its name: `STRIPE_KEY`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `chosen`](../php-app/chosen.md) · exact · package `laravel/cashier`, and 1 relation of a part inside · [`chosen/composer.json:7`](../../../chosen/composer.json#L7)

## Neighbours

```mermaid
flowchart TB
  php_app__chosen("Laravel app chosen · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  php_app__chosen --> outside_service__service_stripe
  classDef this stroke-width:3px
```
