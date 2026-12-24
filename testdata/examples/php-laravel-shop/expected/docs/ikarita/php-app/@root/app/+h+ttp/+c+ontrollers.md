---
type: Part
title: "Laravel controllers app/Http/Controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Http`](../+h+ttp.md) › Laravel controllers `app/Http/Controllers`

# Laravel controllers `app/Http/Controllers`

- Kind: Laravel controllers
- Code: [`app/Http/Controllers/Controller.php`](../../../../../../app/Http/Controllers/Controller.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /orders/{order}` · [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:14`](../../../../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:19`](../../../../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/show.blade.php`](../../../../../../resources/views/orders/show.blade.php)

## Uses

- [folder `resources`](../../resources.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:16`](../../../../../../app/Http/Controllers/OrderController.php#L16)
- [Laravel events `app/Events`](../+e+vents.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../../app/Http/Controllers/OrderController.php#L5)
- [Eloquent models `app/Models`](../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:6`](../../../../../../app/Http/Controllers/OrderController.php#L6)
- [folder `app/Services`](../+s+ervices.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../../app/Http/Controllers/OrderController.php#L7)

## Used by

- [routes `routes`](../../routes.md) · exact · 1 relation of a part inside · [`routes/web.php:6`](../../../../../../routes/web.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__resources
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers ["Laravel controllers Controllers"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pontroller_T2ephp["PHP file Controller.php"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp["PHP file OrderController.php"]
  end
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__resources
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Controllers/Controller.php`](+c+ontrollers/+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · Shows an order to its customer and gives the money back. · uses 4, used by 1
