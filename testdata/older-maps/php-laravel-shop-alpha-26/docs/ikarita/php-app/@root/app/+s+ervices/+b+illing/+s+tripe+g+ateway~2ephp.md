---
type: Part
title: "PHP file app/Services/Billing/StripeGateway.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `shop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Services`](../../+s+ervices.md) › [folder `app/Services/Billing`](../+b+illing.md) › PHP file `app/Services/Billing/StripeGateway.php`

# PHP file `app/Services/Billing/StripeGateway.php`

- Kind: PHP file
- Code: [`app/Services/Billing/StripeGateway.php`](../../../../../../../app/Services/Billing/StripeGateway.php)

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

The doc comment:

> Moves the money with Stripe.

## Entry points and pages

None.

## Uses

- [folder `app/Contracts`](../../+c+ontracts.md) · exact · 1 relation of a part inside · [`app/Services/Billing/StripeGateway.php:5`](../../../../../../../app/Services/Billing/StripeGateway.php#L5)
- [payment service `Stripe`](../../../../../outside-service/service-stripe.md) · exact · package `stripe/stripe-php` · [`app/Services/Billing/StripeGateway.php:6`](../../../../../../../app/Services/Billing/StripeGateway.php#L6)

## Used by

- [service providers `app/Providers`](../../+p+roviders.md) · exact · 1 relation of a part inside · [`app/Providers/AppServiceProvider.php:6`](../../../../../../../app/Providers/AppServiceProvider.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp["PHP file StripeGateway.php"]:::this
  php_app___Aroot__app___Pc_Pontracts["folder Contracts"]:::outside
  php_app___Aroot__app___Pp_Providers["service providers Providers"]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp --> outside_service__service_stripe
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Ps_Pervices___Pb_Pilling___Ps_Ptripe_Pg_Pateway_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
