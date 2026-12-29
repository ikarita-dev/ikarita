---
type: Part
title: "Laravel app garden"
description: "A garden that many people share: its beds and what they harvest."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `garden`

# Laravel app `garden`

- Kind: Laravel app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `laravel/framework`

## What it does

The `description` in `composer.json`: A garden that many people share: its beds and what they harvest.

Not on the map: 3 scripts, 1 configuration file.

## Entry points and pages

- REST `DELETE /harvests/{harvest}` · [PHP file `app/Http/Controllers/HarvestController.php`](@root/app/+h+ttp/+c+ontrollers/+h+arvest+c+ontroller~2ephp.md) · [`app/Http/Controllers/HarvestController.php:22`](../../../app/Http/Controllers/HarvestController.php#L22)
- REST `GET /` · [PHP file `app/Http/Controllers/BedController.php`](@root/app/+h+ttp/+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`app/Http/Controllers/BedController.php:12`](../../../app/Http/Controllers/BedController.php#L12)
- REST `GET /beds/{bed}` · [PHP file `app/Http/Controllers/BedController.php`](@root/app/+h+ttp/+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`app/Http/Controllers/BedController.php:17`](../../../app/Http/Controllers/BedController.php#L17)
- REST `POST /beds/{bed}/harvests` · [PHP file `app/Http/Controllers/HarvestController.php`](@root/app/+h+ttp/+c+ontrollers/+h+arvest+c+ontroller~2ephp.md) · [`app/Http/Controllers/HarvestController.php:14`](../../../app/Http/Controllers/HarvestController.php#L14)
- Page `beds/index.blade.php` · [PHP file `app/Http/Controllers/BedController.php`](@root/app/+h+ttp/+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`resources/views/beds/index.blade.php`](../../../resources/views/beds/index.blade.php)
- Page `beds/show.blade.php` · [PHP file `app/Http/Controllers/BedController.php`](@root/app/+h+ttp/+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`resources/views/beds/show.blade.php`](../../../resources/views/beds/show.blade.php)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · 3 relations of parts inside · [`app/Http/Controllers/HarvestController.php:7`](../../../app/Http/Controllers/HarvestController.php#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  php_app___Aroot("Laravel app garden · website"):::this
  php_app___Aroot --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph php_app___Aroot ["Laravel app garden · website"]
    php_app___Aroot__config["settings config"]
    php_app___Aroot__app["folder app"]
    php_app___Aroot__routes["routes routes"]
    php_app___Aroot__resources_views["templates resources/views"]
  end
  php_app___Aroot__app --> data_store__database_postgresql
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `1 .php`. · uses 0, used by 0
- [routes `routes`](@root/routes.md) · Routes. · uses 1, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 2, used by 1
- [templates `resources/views`](@root/resources-views.md) · Templates: files `2 .php`. · uses 0, used by 1
