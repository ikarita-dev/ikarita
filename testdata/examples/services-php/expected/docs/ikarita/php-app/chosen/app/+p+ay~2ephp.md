---
type: Part
title: "PHP file chosen/app/Pay.php"
description: "Takes the money with Stripe, which the package cashier brings."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `chosen`](../../chosen.md) › [folder `chosen/app`](../app.md) › PHP file `chosen/app/Pay.php`

# PHP file `chosen/app/Pay.php`

- Kind: PHP file
- Code: [`chosen/app/Pay.php`](../../../../../chosen/app/Pay.php)

## What it does

> Takes the money with Stripe, which the package cashier brings.

## Entry points and pages

None.

## Uses

- [settings `chosen/config`](../config.md) · approximate · uses `chosen/config/services.php` · [`chosen/app/Pay.php:12`](../../../../../chosen/app/Pay.php#L12)
- [payment service `Stripe`](../../../outside-service/service-stripe.md) · exact · package `laravel/cashier` · [`chosen/app/Pay.php:5`](../../../../../chosen/app/Pay.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__chosen__config["settings config"]:::outside
  php_app__chosen__app___Pp_Pay_T2ephp["PHP file Pay.php"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app__chosen__app___Pp_Pay_T2ephp -.-> php_app__chosen__config
  php_app__chosen__app___Pp_Pay_T2ephp --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
