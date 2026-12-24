---
type: Part
title: "PHP file app/Http/Controllers/OrderController.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `bakery`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/OrderController.php`

# PHP file `app/Http/Controllers/OrderController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/OrderController.php`](../../../../../../../app/Http/Controllers/OrderController.php)
- Base class: `Controller`

## What it does

No description yet.

## Entry points and pages

- REST `DELETE /line-items/{line_item}` · [`app/Http/Controllers/OrderController.php:19`](../../../../../../../app/Http/Controllers/OrderController.php#L19)
- REST `GET /orders` · [`app/Http/Controllers/OrderController.php:9`](../../../../../../../app/Http/Controllers/OrderController.php#L9)
- REST `GET /orders/{order}` · [`app/Http/Controllers/OrderController.php:14`](../../../../../../../app/Http/Controllers/OrderController.php#L14)
- Page `orders/index.blade.php` · [`resources/views/orders/index.blade.php`](../../../../../../../resources/views/orders/index.blade.php)
- Page `orders/show.blade.php` · [`resources/views/orders/show.blade.php`](../../../../../../../resources/views/orders/show.blade.php)

## Uses

- [folder `resources`](../../../resources.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:11`](../../../../../../../app/Http/Controllers/OrderController.php#L11)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../../../app/Http/Controllers/OrderController.php#L5)

Indirect: 4 more parts, through the parts above.

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `GET /orders` · [`routes/web.php:17`](../../../../../../../routes/web.php#L17)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp["PHP file OrderController.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__resources
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
