---
type: Part
title: "PHP file app/Models/Harvest.php"
description: "What a person took from a bed on one day."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `garden`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Harvest.php`

# PHP file `app/Models/Harvest.php`

- Kind: PHP file
- Code: [`app/Models/Harvest.php`](../../../../../../app/Models/Harvest.php)

## What it does

> What a person took from a bed on one day.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `laravel/framework` · [`app/Models/Harvest.php:5`](../../../../../../app/Models/Harvest.php#L5)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/HarvestController.php:5`](../../../../../../app/Http/Controllers/HarvestController.php#L5)

## Addresses to check

- `/beds/{bed}/harvests`, `/harvests/{harvest}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Ph_Parvest_T2ephp["PHP file Harvest.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Ph_Parvest_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Ph_Parvest_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
