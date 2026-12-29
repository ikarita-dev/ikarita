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

- REST `DELETE /harvests/{harvest}` · [`app/Http/Controllers/HarvestController.php:20`](../../../../../../../app/Http/Controllers/HarvestController.php#L20)
- REST `POST /beds/{bed}/harvests` · [`app/Http/Controllers/HarvestController.php:13`](../../../../../../../app/Http/Controllers/HarvestController.php#L13)

## Uses

- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/HarvestController.php:5`](../../../../../../../app/Http/Controllers/HarvestController.php#L5)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `POST /beds/{bed}/harvests` · [`routes/web.php:9`](../../../../../../../routes/web.php#L9)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp["PHP file HarvestController.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Ph_Parvest_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
