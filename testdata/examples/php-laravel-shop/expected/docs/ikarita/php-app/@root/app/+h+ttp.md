---
type: Part
title: "folder app/Http"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `shop`](../../@root.md) › [folder `app`](../app.md) › folder `app/Http`

# folder `app/Http`

- Kind: folder
- Code: [`app/Http/Controllers/Controller.php`](../../../../../app/Http/Controllers/Controller.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /orders/{order}` · [PHP file `app/Http/Controllers/OrderController.php`](+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:14`](../../../../../app/Http/Controllers/OrderController.php#L14)
- REST `POST /orders/{order}/refund` · [PHP file `app/Http/Controllers/OrderController.php`](+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/OrderController.php:19`](../../../../../app/Http/Controllers/OrderController.php#L19)
- Page `orders/show.blade.php` · [PHP file `app/Http/Controllers/OrderController.php`](+h+ttp/+c+ontrollers/+o+rder+c+ontroller~2ephp.md) · [`resources/views/orders/show.blade.php`](../../../../../resources/views/orders/show.blade.php)

## Uses

- [folder `resources`](../resources.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:16`](../../../../../app/Http/Controllers/OrderController.php#L16)
- [Laravel events `app/Events`](+e+vents.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:5`](../../../../../app/Http/Controllers/OrderController.php#L5)
- [Eloquent models `app/Models`](+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:6`](../../../../../app/Http/Controllers/OrderController.php#L6)
- [folder `app/Services`](+s+ervices.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:7`](../../../../../app/Http/Controllers/OrderController.php#L7)

Indirect: 5 more parts, through the parts above.

## Used by

- [routes `routes`](../routes.md) · exact · 1 relation of a part inside · [`routes/web.php:6`](../../../../../routes/web.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  php_app___Aroot__app___Ps_Pervices["folder Services"]
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__resources
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Pe_Pvents["Laravel events Events"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__app___Ps_Pervices["folder Services"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp ["folder Http"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]
  end
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__resources
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Laravel controllers `app/Http/Controllers`](+h+ttp/+c+ontrollers.md) · No description yet. · uses 4, used by 1
