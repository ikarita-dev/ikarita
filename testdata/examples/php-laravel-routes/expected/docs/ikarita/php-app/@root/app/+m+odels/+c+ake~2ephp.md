---
type: Part
title: "PHP file app/Models/Cake.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `bakery`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Cake.php`

# PHP file `app/Models/Cake.php`

- Kind: PHP file
- Code: [`app/Models/Cake.php`](../../../../../../app/Models/Cake.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../data-store/database-postgresql.md) · exact · package `laravel/framework` · [`app/Models/Cake.php:5`](../../../../../../app/Models/Cake.php#L5)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/CakeController.php:5`](../../../../../../app/Http/Controllers/CakeController.php#L5)

## Addresses to check

- `/api/cakes`, `/api/cakes/{cake}`, `/cakes`, `/cakes/{cake}`, `/cakes/{cake}/edit`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Pm_Podels___Pc_Pake_T2ephp["PHP file Cake.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Pc_Pake_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pc_Pake_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
