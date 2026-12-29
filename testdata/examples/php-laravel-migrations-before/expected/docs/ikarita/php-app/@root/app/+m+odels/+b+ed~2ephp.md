---
type: Part
title: "PHP file app/Models/Bed.php"
description: "One bed of the garden, with its number."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `garden`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Bed.php`

# PHP file `app/Models/Bed.php`

- Kind: PHP file
- Code: [`app/Models/Bed.php`](../../../../../../app/Models/Bed.php)

## What it does

> One bed of the garden, with its number.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `laravel/framework` · [`app/Models/Bed.php:5`](../../../../../../app/Models/Bed.php#L5)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/BedController.php:5`](../../../../../../app/Http/Controllers/BedController.php#L5)

## Addresses to check

- `/`, `/beds/{bed}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Pb_Ped_T2ephp["PHP file Bed.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Pb_Ped_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pb_Ped_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
