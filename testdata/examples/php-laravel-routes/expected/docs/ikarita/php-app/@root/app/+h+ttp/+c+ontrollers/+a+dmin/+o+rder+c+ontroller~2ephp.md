---
type: Part
title: "PHP file app/Http/Controllers/Admin/OrderController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [Laravel app `bakery`](../../../../../@root.md) › [folder `app`](../../../../app.md) › [folder `app/Http`](../../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../../+c+ontrollers.md) › [folder `app/Http/Controllers/Admin`](../+a+dmin.md) › PHP file `app/Http/Controllers/Admin/OrderController.php`

# PHP file `app/Http/Controllers/Admin/OrderController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/Admin/OrderController.php`](../../../../../../../../app/Http/Controllers/Admin/OrderController.php)
- Base class: `Controller`

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin/orders` · [`app/Http/Controllers/Admin/OrderController.php:10`](../../../../../../../../app/Http/Controllers/Admin/OrderController.php#L10)
- REST `PATCH /admin/orders/{order}` · [`app/Http/Controllers/Admin/OrderController.php:15`](../../../../../../../../app/Http/Controllers/Admin/OrderController.php#L15)

## Uses

- [Eloquent models `app/Models`](../../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/Admin/OrderController.php:6`](../../../../../../../../app/Http/Controllers/Admin/OrderController.php#L6)

## Used by

- [folder `resources`](../../../../resources.md) · approximate · 1 relation of a part inside · [`resources/js/cakes.js:7`](../../../../../../../../resources/js/cakes.js#L7)
- [routes `routes`](../../../../routes.md) · exact · runs `GET /admin/orders` · [`routes/web.php:24`](../../../../../../../../routes/web.php#L24)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp["PHP file OrderController.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources -.-> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
