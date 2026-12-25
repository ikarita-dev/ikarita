---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`app/Models/Cake.php:5`](../../../app/Models/Cake.php#L5)

## Used for

`bakery › app › Models ›`

- [PHP file `app/Models/Cake.php`](../php-app/@root/app/+m+odels/+c+ake~2ephp.md): No description yet. Package `laravel/framework`.
- [PHP file `app/Models/Order.php`](../php-app/@root/app/+m+odels/+o+rder~2ephp.md): No description yet. Package `laravel/framework`.

## What it does

- Package: `laravel/framework in composer.json`
- engine by default (the environment can change it): [`.env.example:1`](../../../.env.example#L1)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `bakery`](../php-app/@root.md) · exact · 2 relations of parts inside · [`app/Models/Cake.php:5`](../../../app/Models/Cake.php#L5)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  php_app___Aroot("Laravel app bakery · website")
  php_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
