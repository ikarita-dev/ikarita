---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`chosen/app/Models/Bill.php:5`](../../../chosen/app/Models/Bill.php#L5)

## Used for

`chosen › app › Models ›`

- [PHP file `chosen/app/Models/Bill.php`](../php-app/chosen/app/+m+odels/+b+ill~2ephp.md): No description yet. Package `laravel/framework`.

`plain ›`

- [PHP file `plain/db.php`](../php-app/plain/db~2ephp.md): No description yet. Package `ext-pgsql`.

## What it does

- Package: `ext-pgsql in plain/db.php`
- Package: `laravel/framework in chosen/composer.json`
- engine by default (the environment can change it): [`chosen/.env.example:2`](../../../chosen/.env.example#L2)
- Variable with its name: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `chosen`](../php-app/chosen.md) · exact · 1 relation of a part inside · [`chosen/app/Models/Bill.php:5`](../../../chosen/app/Models/Bill.php#L5)
- [PHP website `plain`](../php-app/plain.md) · exact · 1 relation of a part inside · [`plain/db.php:4`](../../../plain/db.php#L4)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  php_app__chosen("Laravel app chosen · website")
  php_app__plain("PHP website plain")
  php_app__chosen --> data_store__database_postgresql
  php_app__plain --> data_store__database_postgresql
  classDef this stroke-width:3px
```
