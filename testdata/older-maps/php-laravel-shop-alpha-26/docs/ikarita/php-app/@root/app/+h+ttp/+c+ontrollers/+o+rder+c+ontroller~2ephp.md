---
type: Part
title: "PHP file app/Http/Controllers/OrderController.php"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `shop`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/OrderController.php`

# PHP file `app/Http/Controllers/OrderController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/OrderController.php`](../../../../../../../app/Http/Controllers/OrderController.php)
- Base class: `Controller`

## What it does

The description file:

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

The doc comment:

> Shows an order to its customer and gives the money back.

## Entry points and pages

- REST `GET /orders/{order}` · [`app/Http/Controllers/OrderController.php:14`](../../../../../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [`app/Http/Controllers/OrderController.php:19`](../../../../../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [`resources/views/orders/show.blade.php`](../../../../../../../resources/views/orders/show.blade.php)

## Uses

- [Laravel events `app/Events`](../../+e+vents.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../../../app/Http/Controllers/OrderController.php#L5)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:6`](../../../../../../../app/Http/Controllers/OrderController.php#L6)
- [folder `app/Services`](../../+s+ervices.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../../../app/Http/Controllers/OrderController.php#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp["PHP file OrderController.php"]:::this
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Ps_Pervices
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
