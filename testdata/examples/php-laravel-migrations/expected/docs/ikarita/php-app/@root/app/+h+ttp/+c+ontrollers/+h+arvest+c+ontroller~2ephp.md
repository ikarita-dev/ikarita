---
type: Part
title: "PHP file app/Http/Controllers/HarvestController.php"
description: "Writes down what a person took home."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `garden`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/HarvestController.php`

# PHP file `app/Http/Controllers/HarvestController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/HarvestController.php`](../../../../../../../app/Http/Controllers/HarvestController.php)

## What it does

> Writes down what a person took home.

## Entry points and pages

- REST `DELETE /harvests/{harvest}` · [`app/Http/Controllers/HarvestController.php:22`](../../../../../../../app/Http/Controllers/HarvestController.php#L22)
- REST `POST /beds/{bed}/harvests` · [`app/Http/Controllers/HarvestController.php:14`](../../../../../../../app/Http/Controllers/HarvestController.php#L14)

## Uses

- [PostgreSQL database `PostgreSQL`](../../../../../data-store/database-postgresql.md) · exact · package `laravel/framework` · [`app/Http/Controllers/HarvestController.php:7`](../../../../../../../app/Http/Controllers/HarvestController.php#L7)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/HarvestController.php:5`](../../../../../../../app/Http/Controllers/HarvestController.php#L5)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `POST /beds/{bed}/harvests` · [`routes/web.php:9`](../../../../../../../routes/web.php#L9)

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp["PHP file HarvestController.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp --> data_store__database_postgresql
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
