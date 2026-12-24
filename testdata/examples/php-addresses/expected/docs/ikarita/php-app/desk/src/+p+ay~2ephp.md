---
type: Part
title: "PHP file desk/src/Pay.php"
description: "Asks the bank if a trip is paid."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `desk`](../../desk.md) › [folder `desk/src`](../src.md) › PHP file `desk/src/Pay.php`

# PHP file `desk/src/Pay.php`

- Kind: PHP file
- Code: [`desk/src/Pay.php`](../../../../../desk/src/Pay.php)

## What it does

> Asks the bank if a trip is paid.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../../../outside-service/service-stripe.md) · approximate · address `api.stripe.com` · [`desk/src/Pay.php:16`](../../../../../desk/src/Pay.php#L16)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__desk__src___Pp_Pay_T2ephp["PHP file Pay.php"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app__desk__src___Pp_Pay_T2ephp -.-> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
