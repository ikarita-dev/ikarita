---
type: Part
title: "folder app"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `shop`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/Contracts/Gateway.php`](../../../../app/Contracts/Gateway.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

- REST `GET /orders/{order}` · [PHP file `app/Http/Controllers/OrderController.php`](app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:14`](../../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [PHP file `app/Http/Controllers/OrderController.php`](app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:19`](../../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/show.blade.php`](../../../../resources/views/orders/show.blade.php)

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`app/Models/Customer.php:5`](../../../../app/Models/Customer.php#L5)
- [object storage `S3 storage`](../../outside-service/service-s3.md) · exact · 1 relation of a part inside · [`app/Jobs/StoreReceipt.php:5`](../../../../app/Jobs/StoreReceipt.php#L5)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/Services/Billing/StripeGateway.php:6`](../../../../app/Services/Billing/StripeGateway.php#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__app["folder app"]:::this
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app___Aroot__app --> data_store__database_mysql
  php_app___Aroot__app --> outside_service__service_s3
  php_app___Aroot__app --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 10 parts inside, 3 related parts outside and 16 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Http`](app/+h+ttp.md) · Text of this part for the test. · uses 3, used by 0
- [event listeners `app/Listeners`](app/+l+isteners.md) · Text of this part for the test. · uses 2, used by 0
- [service providers `app/Providers`](app/+p+roviders.md) · Text of this part for the test. · uses 2, used by 0

### Row 2

- [Laravel events `app/Events`](app/+e+vents.md) · Text of this part for the test. · uses 1, used by 2
- [folder `app/Services`](app/+s+ervices.md) · Text of this part for the test. · uses 4, used by 2

### Row 3

- [PHP file `app/helpers.php`](app/helpers~2ephp.md) · Text of this part for the test. · uses 0, used by 1
- [folder `app/Contracts`](app/+c+ontracts.md) · Text of this part for the test. · uses 0, used by 2
- [queued jobs `app/Jobs`](app/+j+obs.md) · Text of this part for the test. · uses 1, used by 1
- [Eloquent models `app/Models`](app/+m+odels.md) · Text of this part for the test. · uses 2, used by 4
- [folder `app/Observers`](app/+o+bservers.md) · Text of this part for the test. · uses 1, used by 1
