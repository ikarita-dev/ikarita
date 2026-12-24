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
- Code: [`importmap.php:9`](../../../importmap.php#L9)

## Used for

`library › assets ›`

- [JavaScript file `assets/app.js`](../php-app/@root/assets/app~2ejs.md): Starts the pages of the library. Package `@stripe/stripe-js`.

## What it does

- Package: `@stripe/stripe-js 4.0.0 in importmap.php`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Symfony app `library`](../php-app/@root.md) · exact · package `@stripe/stripe-js`, and 1 relation of a part inside · [`importmap.php:9`](../../../importmap.php#L9)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Symfony app library · website")
  outside_service__service_stripe[/"payment service Stripe"/]:::this
  php_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```
