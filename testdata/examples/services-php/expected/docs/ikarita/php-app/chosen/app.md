---
type: Part
title: "folder chosen/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `chosen`](../chosen.md) › folder `chosen/app`

# folder `chosen/app`

- Kind: folder
- Code: [`chosen/app/Models/Bill.php`](../../../../chosen/app/Models/Bill.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [settings `chosen/config`](config.md) · approximate · 1 relation of a part inside · [`chosen/app/Pay.php:12`](../../../../chosen/app/Pay.php#L12)
- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`chosen/app/Models/Bill.php:5`](../../../../chosen/app/Models/Bill.php#L5)
- [payment service `Stripe`](../../outside-service/service-stripe.md) · exact · 1 relation of a part inside · [`chosen/app/Pay.php:5`](../../../../chosen/app/Pay.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app__chosen__config["settings config"]
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app__chosen__app["folder app"]:::this
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  php_app__chosen__app -.-> php_app__chosen__config
  php_app__chosen__app --> data_store__database_postgresql
  php_app__chosen__app --> outside_service__service_stripe
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app__chosen__config["settings config"]:::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app__chosen__app ["folder app"]
    php_app__chosen__app___Pp_Pay_T2ephp["PHP file Pay.php"]
    php_app__chosen__app___Pm_Podels["Eloquent models Models"]
  end
  php_app__chosen__app___Pp_Pay_T2ephp -.-> php_app__chosen__config
  php_app__chosen__app___Pp_Pay_T2ephp --> outside_service__service_stripe
  php_app__chosen__app___Pm_Podels --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `chosen/app/Pay.php`](app/+p+ay~2ephp.md) · Takes the money with Stripe, which the package cashier brings. · uses 2, used by 0
- [Eloquent models `chosen/app/Models`](app/+m+odels.md) · No description yet. · uses 1, used by 0
