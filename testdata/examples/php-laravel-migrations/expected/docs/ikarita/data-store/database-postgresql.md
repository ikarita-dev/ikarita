---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`app/Http/Controllers/HarvestController.php:7`](../../../app/Http/Controllers/HarvestController.php#L7)

## Used for

`garden › app › Http › Controllers ›`

- [PHP file `app/Http/Controllers/HarvestController.php`](../php-app/@root/app/+h+ttp/+c+ontrollers/+h+arvest+c+ontroller~2ephp.md): Writes down what a person took home. Package `laravel/framework`.

`garden › app › Models ›`

- [PHP file `app/Models/Bed.php`](../php-app/@root/app/+m+odels/+b+ed~2ephp.md): One bed of the garden, with its number. Package `laravel/framework`.
- [PHP file `app/Models/Harvest.php`](../php-app/@root/app/+m+odels/+h+arvest~2ephp.md): What a person took from a bed on one day. Package `laravel/framework`.

## What it does

- Package: `laravel/framework in composer.json`
- engine by default (the environment can change it): [`config/database.php:4`](../../../config/database.php#L4)

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Laravel app `garden`](../php-app/@root.md) · exact · 3 relations of parts inside · [`app/Http/Controllers/HarvestController.php:7`](../../../app/Http/Controllers/HarvestController.php#L7)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  php_app___Aroot("Laravel app garden · website")
  php_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```
