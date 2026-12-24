---
type: Part
title: "PHP file app/Http/Controllers/OrderController.php"
description: "Shows an order to its customer and gives the money back."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `shop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/OrderController.php`

# PHP file `app/Http/Controllers/OrderController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/OrderController.php`](../../../../../../../app/Http/Controllers/OrderController.php)
- Base class: `Controller`

## What it does

> Shows an order to its customer and gives the money back.

## Entry points and pages

- REST `GET /orders/{order}` · [`app/Http/Controllers/OrderController.php:14`](../../../../../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [`app/Http/Controllers/OrderController.php:19`](../../../../../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [`resources/views/orders/show.blade.php`](../../../../../../../resources/views/orders/show.blade.php)

## Uses

- [folder `resources`](../../../resources.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:16`](../../../../../../../app/Http/Controllers/OrderController.php#L16)
- [Laravel events `app/Events`](../../+e+vents.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../../../app/Http/Controllers/OrderController.php#L5)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:6`](../../../../../../../app/Http/Controllers/OrderController.php#L6)
- [folder `app/Services`](../../+s+ervices.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../../../app/Http/Controllers/OrderController.php#L7)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `GET /orders/{order}` · [`routes/web.php:6`](../../../../../../../routes/web.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp["PHP file OrderController.php"]:::this
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__resources
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
