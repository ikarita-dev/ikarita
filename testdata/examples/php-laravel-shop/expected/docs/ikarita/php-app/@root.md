---
type: Part
title: "Laravel app shop"
description: "Orders and receipts for small sellers."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `shop`

# Laravel app `shop`

- Kind: Laravel app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `laravel/framework`, `vite`

## What it does

The `description` in `composer.json`: Orders and receipts for small sellers.

Not on the map: 1 test, 2 scripts, 3 configuration files.

## Entry points and pages

- REST `GET /orders/{order}` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:14`](../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:19`](../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](@root/app/+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/show.blade.php`](../../../resources/views/orders/show.blade.php)

## Uses

- [MySQL database `MySQL`](../data-store/database-mysql.md) · exact · 2 relations of parts inside · [`app/Models/Customer.php:5`](../../../app/Models/Customer.php#L5)
- [object storage `S3 storage`](../outside-service/service-s3.md) · exact · package `aws/aws-sdk-php`, and 1 relation of a part inside · [`composer.json:7`](../../../composer.json#L7)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe/stripe-php`, and 1 relation of a part inside · [`composer.json:9`](../../../composer.json#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]
  php_app___Aroot("Laravel app shop · website"):::this
  outside_service__service_s3[/"object storage S3 storage"/]
  outside_service__service_stripe[/"payment service Stripe"/]
  php_app___Aroot --> data_store__database_mysql
  php_app___Aroot --> outside_service__service_s3
  php_app___Aroot --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 5 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  data_store__database_mysql[("MySQL database MySQL")]:::outside
  outside_service__service_s3[/"object storage S3 storage"/]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app___Aroot ["Laravel app shop · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__resources["folder resources"]
    php_app___Aroot__app["folder app"]
    php_app___Aroot__routes["routes routes"]
    php_app___Aroot__public["static folder public"]
  end
  php_app___Aroot__app --> data_store__database_mysql
  php_app___Aroot__app --> php_app___Aroot__resources
  php_app___Aroot__app --> outside_service__service_s3
  php_app___Aroot__app --> outside_service__service_stripe
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `2 .php`. · uses 0, used by 0
- [routes `routes`](@root/routes.md) · Routes. · uses 1, used by 0
- [static folder `public`](@root/public.md) · Static folder: files `1 .ico`. · uses 0, used by 0

### Row 2

- [folder `resources`](@root/resources.md) · No description yet. · uses 0, used by 1
- [folder `app`](@root/app.md) · No description yet. · uses 4, used by 1
