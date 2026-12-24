---
type: Part
title: "PHP file app/Http/Controllers/Admin/OvenController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [Laravel app `bakery`](../../../../../@root.md) › [folder `app`](../../../../app.md) › [folder `app/Http`](../../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../../+c+ontrollers.md) › [folder `app/Http/Controllers/Admin`](../+a+dmin.md) › PHP file `app/Http/Controllers/Admin/OvenController.php`

# PHP file `app/Http/Controllers/Admin/OvenController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/Admin/OvenController.php`](../../../../../../../../app/Http/Controllers/Admin/OvenController.php)
- Base class: `Controller`

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin/oven` · [`app/Http/Controllers/Admin/OvenController.php:9`](../../../../../../../../app/Http/Controllers/Admin/OvenController.php#L9)
- REST `GET /admin/oven/edit` · [`app/Http/Controllers/Admin/OvenController.php:14`](../../../../../../../../app/Http/Controllers/Admin/OvenController.php#L14)
- REST `PATCH /admin/oven` · [`app/Http/Controllers/Admin/OvenController.php:19`](../../../../../../../../app/Http/Controllers/Admin/OvenController.php#L19)
- REST `POST /kitchen/oven/{oven}/open` · [`app/Http/Controllers/Admin/OvenController.php:24`](../../../../../../../../app/Http/Controllers/Admin/OvenController.php#L24)
- REST `PUT /admin/oven` · [`app/Http/Controllers/Admin/OvenController.php:19`](../../../../../../../../app/Http/Controllers/Admin/OvenController.php#L19)

## Uses

None.

## Used by

- [routes `routes`](../../../../routes.md) · exact · runs `POST /kitchen/oven/{oven}/open` · [`routes/kitchen.php:6`](../../../../../../../../routes/kitchen.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Pven_Pc_Pontroller_T2ephp["PHP file OvenController.php"]:::this
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Pven_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
