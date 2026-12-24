---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `shop`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/Contracts/Gateway.php`](../../../../app/Contracts/Gateway.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /orders/{order}` · [PHP file `app/Http/Controllers/OrderController.php`](app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:14`](../../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [PHP file `app/Http/Controllers/OrderController.php`](app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:19`](../../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/show.blade.php`](../../../../resources/views/orders/show.blade.php)

## Uses

- [MySQL database `MySQL`](../../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`app/Models/Customer.php:5`](../../../../app/Models/Customer.php#L5)
- [folder `resources`](resources.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:16`](../../../../app/Http/Controllers/OrderController.php#L16)
- [object storage `S3 storage`](../../outside-service/service-s3.md) · exact · 1 relation of a part inside · [`app/Jobs/StoreReceipt.php:5`](../../../../app/Jobs/StoreReceipt.php#L5)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`app/Services/Billing/StripeGateway.php:6`](../../../../app/Services/Billing/StripeGateway.php#L6)

## Used by

- [routes `routes`](routes.md) · exact · 1 relation of a part inside · [`routes/web.php:6`](../../../../routes/web.php#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  php_app___Aroot__resources["folder resources"]
  php_app___Aroot__app["folder app"]:::this
  php_app___Aroot__routes["routes routes"]
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app___Aroot__app --> data_store__database_mysql
  php_app___Aroot__app --> php_app___Aroot__resources
  php_app___Aroot__app --> outside_service__service_s3
  php_app___Aroot__app --> outside_service__service_stripe
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 10 parts inside, 5 related parts outside and 18 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Http`](app/+h+ttp.md) · No description yet. · uses 4, used by 1
- [event listeners `app/Listeners`](app/+l+isteners.md) · No description yet. · uses 2, used by 0
- [service providers `app/Providers`](app/+p+roviders.md) · No description yet. · uses 2, used by 0

### Row 2

- [Laravel events `app/Events`](app/+e+vents.md) · No description yet. · uses 1, used by 2
- [folder `app/Services`](app/+s+ervices.md) · No description yet. · uses 4, used by 2

### Row 3

- [PHP file `app/helpers.php`](app/helpers~2ephp.md) · Small functions that each part of the shop uses. · uses 0, used by 1
- [folder `app/Contracts`](app/+c+ontracts.md) · No description yet. · uses 0, used by 2
- [queued jobs `app/Jobs`](app/+j+obs.md) · No description yet. · uses 1, used by 1
- [Eloquent models `app/Models`](app/+m+odels.md) · No description yet. · uses 2, used by 4
- [folder `app/Observers`](app/+o+bservers.md) · No description yet. · uses 1, used by 1
