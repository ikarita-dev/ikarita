---
type: Part
title: "Laravel app chosen"
description: "A Laravel app whose .env.example names the engine."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `chosen`

# Laravel app `chosen`

- Kind: Laravel app
- Output: website
- Code: [`chosen/composer.json`](../../../chosen/composer.json)
- Tags: `laravel/framework`

## What it does

The `description` in `composer.json`: A Laravel app whose .env.example names the engine.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`chosen/app/Models/Bill.php:5`](../../../chosen/app/Models/Bill.php#L5)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `laravel/cashier`, and 1 relation of a part inside · [`chosen/composer.json:7`](../../../chosen/composer.json#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  php_app__chosen("Laravel app chosen · website"):::this
  outside_service__service_stripe[/"payment service Stripe"/]
  php_app__chosen --> data_store__database_postgresql
  php_app__chosen --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph php_app__chosen ["Laravel app chosen · website"]
    php_app__chosen__config["settings config"]
    php_app__chosen__app["folder app"]
  end
  php_app__chosen__app -.-> php_app__chosen__config
  php_app__chosen__app --> data_store__database_postgresql
  php_app__chosen__app --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `chosen/app`](chosen/app.md) · No description yet. · uses 3, used by 0

### Row 2

- [settings `chosen/config`](chosen/config.md) · Settings: files `2 .php`. · uses 0, used by 1
