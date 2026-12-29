---
type: Part
title: "PHP file app/Http/Controllers/BedController.php"
description: "Shows the beds of the garden."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `garden`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/BedController.php`

# PHP file `app/Http/Controllers/BedController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/BedController.php`](../../../../../../../app/Http/Controllers/BedController.php)

## What it does

> Shows the beds of the garden.

## Entry points and pages

- REST `GET /` · [`app/Http/Controllers/BedController.php:12`](../../../../../../../app/Http/Controllers/BedController.php#L12)
- REST `GET /beds/{bed}` · [`app/Http/Controllers/BedController.php:17`](../../../../../../../app/Http/Controllers/BedController.php#L17)
- Page `beds/index.blade.php` · [`resources/views/beds/index.blade.php`](../../../../../../../resources/views/beds/index.blade.php)
- Page `beds/show.blade.php` · [`resources/views/beds/show.blade.php`](../../../../../../../resources/views/beds/show.blade.php)

## Uses

- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/BedController.php:5`](../../../../../../../app/Http/Controllers/BedController.php#L5)
- [templates `resources/views`](../../../resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/BedController.php:14`](../../../../../../../app/Http/Controllers/BedController.php#L14)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `GET /` · [`routes/web.php:7`](../../../../../../../routes/web.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp["PHP file BedController.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pb_Ped_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
