---
type: Part
title: "Laravel controllers app/Http/Controllers"
description: "Text of this part for the test."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `shop`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Http`](../+h+ttp.md) › Laravel controllers `app/Http/Controllers`

# Laravel controllers `app/Http/Controllers`

- Kind: Laravel controllers
- Code: [`app/Http/Controllers/Controller.php`](../../../../../../app/Http/Controllers/Controller.php)

## What it does

> Text of this part for the test.

Written by t/m on 2026-12-24, for commit 84036fe.

## Entry points and pages

- REST `GET /orders/{order}` · [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:14`](../../../../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:19`](../../../../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/show.blade.php`](../../../../../../resources/views/orders/show.blade.php)

## Uses

- [Laravel events `app/Events`](../+e+vents.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../../app/Http/Controllers/OrderController.php#L5)
- [Eloquent models `app/Models`](../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:6`](../../../../../../app/Http/Controllers/OrderController.php#L6)
- [folder `app/Services`](../+s+ervices.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../../app/Http/Controllers/OrderController.php#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Ps_Pervices
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers ["Laravel controllers Controllers"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pontroller_T2ephp["PHP file Controller.php"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp["PHP file OrderController.php"]
  end
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Ps_Pervices
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Controllers/Controller.php`](+c+ontrollers/+c+ontroller~2ephp.md) · Text of this part for the test. · uses 0, used by 0
- [PHP file `app/Http/Controllers/OrderController.php`](+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · Text of this part for the test. · uses 3, used by 0
