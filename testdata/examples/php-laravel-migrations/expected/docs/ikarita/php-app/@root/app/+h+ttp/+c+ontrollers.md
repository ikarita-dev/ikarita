---
type: Part
title: "Laravel controllers app/Http/Controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `garden`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Http`](../+h+ttp.md) › Laravel controllers `app/Http/Controllers`

# Laravel controllers `app/Http/Controllers`

- Kind: Laravel controllers
- Code: [`app/Http/Controllers/BedController.php`](../../../../../../app/Http/Controllers/BedController.php)

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /harvests/{harvest}` · [PHP file `app/Http/Controllers/HarvestController.php`](+c+ontrollers/+h+arvest+c+ontroller~2ephp.md) · [`app/Http/Controllers/HarvestController.php:22`](../../../../../../app/Http/Controllers/HarvestController.php#L22)
- REST `GET /` · [PHP file `app/Http/Controllers/BedController.php`](+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`app/Http/Controllers/BedController.php:12`](../../../../../../app/Http/Controllers/BedController.php#L12)
- REST `GET /beds/{bed}` · [PHP file `app/Http/Controllers/BedController.php`](+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`app/Http/Controllers/BedController.php:17`](../../../../../../app/Http/Controllers/BedController.php#L17)
- REST `POST /beds/{bed}/harvests` · [PHP file `app/Http/Controllers/HarvestController.php`](+c+ontrollers/+h+arvest+c+ontroller~2ephp.md) · [`app/Http/Controllers/HarvestController.php:14`](../../../../../../app/Http/Controllers/HarvestController.php#L14)
- Page `beds/index.blade.php` · [PHP file `app/Http/Controllers/BedController.php`](+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`resources/views/beds/index.blade.php`](../../../../../../resources/views/beds/index.blade.php)
- Page `beds/show.blade.php` · [PHP file `app/Http/Controllers/BedController.php`](+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · [`resources/views/beds/show.blade.php`](../../../../../../resources/views/beds/show.blade.php)

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/HarvestController.php:7`](../../../../../../app/Http/Controllers/HarvestController.php#L7)
- [Eloquent models `app/Models`](../+m+odels.md) · exact · 2 relations of parts inside · [`app/Http/Controllers/BedController.php:5`](../../../../../../app/Http/Controllers/BedController.php#L5)
- [templates `resources/views`](../../resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/BedController.php:14`](../../../../../../app/Http/Controllers/BedController.php#L14)

## Used by

- [routes `routes`](../../routes.md) · exact · 2 relations of parts inside · [`routes/web.php:7`](../../../../../../routes/web.php#L7)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> data_store__database_postgresql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 4 related parts outside and 6 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers ["Laravel controllers Controllers"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp["PHP file BedController.php"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp["PHP file HarvestController.php"]
  end
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Controllers/BedController.php`](+c+ontrollers/+b+ed+c+ontroller~2ephp.md) · Shows the beds of the garden. · uses 2, used by 1
- [PHP file `app/Http/Controllers/HarvestController.php`](+c+ontrollers/+h+arvest+c+ontroller~2ephp.md) · Writes down what a person took home. · uses 2, used by 1
