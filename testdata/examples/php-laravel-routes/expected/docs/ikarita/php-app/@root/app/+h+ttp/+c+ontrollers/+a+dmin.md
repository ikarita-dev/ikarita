---
type: Part
title: "folder app/Http/Controllers/Admin"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `bakery`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › folder `app/Http/Controllers/Admin`

# folder `app/Http/Controllers/Admin`

- Kind: folder
- Code: [`app/Http/Controllers/Admin/OrderController.php`](../../../../../../../app/Http/Controllers/Admin/OrderController.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /admin/orders` · [PHP file `app/Http/Controllers/Admin/OrderController.php`](+a+dmin/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OrderController.php:10`](../../../../../../../app/Http/Controllers/Admin/OrderController.php#L10)
- REST `GET /admin/oven` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:9`](../../../../../../../app/Http/Controllers/Admin/OvenController.php#L9)
- REST `GET /admin/oven/edit` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:14`](../../../../../../../app/Http/Controllers/Admin/OvenController.php#L14)
- REST `PATCH /admin/orders/{order}` · [PHP file `app/Http/Controllers/Admin/OrderController.php`](+a+dmin/+o+rder+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OrderController.php:15`](../../../../../../../app/Http/Controllers/Admin/OrderController.php#L15)
- REST `PATCH /admin/oven` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:19`](../../../../../../../app/Http/Controllers/Admin/OvenController.php#L19)
- REST `POST /kitchen/oven/{oven}/open` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:24`](../../../../../../../app/Http/Controllers/Admin/OvenController.php#L24)
- REST `PUT /admin/oven` · [PHP file `app/Http/Controllers/Admin/OvenController.php`](+a+dmin/+o+ven+c+ontroller~2ephp.md) · [`app/Http/Controllers/Admin/OvenController.php:19`](../../../../../../../app/Http/Controllers/Admin/OvenController.php#L19)

## Uses

- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/Admin/OrderController.php:6`](../../../../../../../app/Http/Controllers/Admin/OrderController.php#L6)

## Used by

- [folder `resources`](../../../resources.md) · approximate · 1 relation of a part inside · [`resources/js/cakes.js:7`](../../../../../../../resources/js/cakes.js#L7)
- [routes `routes`](../../../routes.md) · exact · 2 relations of parts inside · [`routes/web.php:24`](../../../../../../../routes/web.php#L24)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin["folder Admin"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources -.-> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin ["folder Admin"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp["PHP file OrderController.php"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Pven_Pc_Pontroller_T2ephp["PHP file OvenController.php"]
  end
  php_app___Aroot__resources -.-> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Prder_Pc_Pontroller_T2ephp
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pa_Pdmin___Po_Pven_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Controllers/Admin/OrderController.php`](+a+dmin/+o+rder+c+ontroller~2ephp.md) · No description yet. · uses 1, used by 2
- [PHP file `app/Http/Controllers/Admin/OvenController.php`](+a+dmin/+o+ven+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
