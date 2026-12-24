---
type: Part
title: "PHP file app/Http/Controllers/CakeController.php"
description: "Shows the cakes of the bakery and changes them."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `bakery`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/CakeController.php`

# PHP file `app/Http/Controllers/CakeController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/CakeController.php`](../../../../../../../app/Http/Controllers/CakeController.php)
- Base class: `Controller`

## What it does

> Shows the cakes of the bakery and changes them.

## Entry points and pages

- REST `DELETE /cakes/{cake}` · [`app/Http/Controllers/CakeController.php:45`](../../../../../../../app/Http/Controllers/CakeController.php#L45)
- REST `GET /*` · [`app/Http/Controllers/CakeController.php:55`](../../../../../../../app/Http/Controllers/CakeController.php#L55)
- REST `GET /api/cakes` · [`app/Http/Controllers/CakeController.php:13`](../../../../../../../app/Http/Controllers/CakeController.php#L13)
- REST `GET /api/cakes/{cake}` · [`app/Http/Controllers/CakeController.php:28`](../../../../../../../app/Http/Controllers/CakeController.php#L28)
- REST `GET /cakes` · [`app/Http/Controllers/CakeController.php:13`](../../../../../../../app/Http/Controllers/CakeController.php#L13)
- REST `GET /cakes/create` · [`app/Http/Controllers/CakeController.php:18`](../../../../../../../app/Http/Controllers/CakeController.php#L18)
- REST `GET /cakes/{cake}` · [`app/Http/Controllers/CakeController.php:28`](../../../../../../../app/Http/Controllers/CakeController.php#L28)
- REST `GET /cakes/{cake}/edit` · [`app/Http/Controllers/CakeController.php:33`](../../../../../../../app/Http/Controllers/CakeController.php#L33)
- REST `GET /…/map` · [`app/Http/Controllers/CakeController.php:50`](../../../../../../../app/Http/Controllers/CakeController.php#L50)
- REST `PATCH /cakes/{cake}` · [`app/Http/Controllers/CakeController.php:38`](../../../../../../../app/Http/Controllers/CakeController.php#L38)
- REST `POST /cakes` · [`app/Http/Controllers/CakeController.php:23`](../../../../../../../app/Http/Controllers/CakeController.php#L23)
- REST `PUT /cakes/{cake}` · [`app/Http/Controllers/CakeController.php:38`](../../../../../../../app/Http/Controllers/CakeController.php#L38)
- Page `Cakes/Index.vue` · [`resources/js/Pages/Cakes/Index.vue`](../../../../../../../resources/js/Pages/Cakes/Index.vue)
- Page `cakes/form.blade.php` · [`resources/views/cakes/form.blade.php`](../../../../../../../resources/views/cakes/form.blade.php)
- Page `cakes/gone.blade.php` · [`resources/views/cakes/gone.blade.php`](../../../../../../../resources/views/cakes/gone.blade.php)
- Page `cakes/old.blade.php` · [`resources/views/cakes/old.blade.php`](../../../../../../../resources/views/cakes/old.blade.php)
- Page `cakes/show.blade.php` · [`resources/views/cakes/show.blade.php`](../../../../../../../resources/views/cakes/show.blade.php)

## Uses

- [folder `resources`](../../../resources.md) · exact · 2 relations of parts inside · [`app/Http/Controllers/CakeController.php:15`](../../../../../../../app/Http/Controllers/CakeController.php#L15)
- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/CakeController.php:5`](../../../../../../../app/Http/Controllers/CakeController.php#L5)

Indirect: 3 more parts, through the parts above.

## Used by

- [folder `resources`](../../../resources.md) · approximate · 1 relation of a part inside · [`resources/js/cakes.js:3`](../../../../../../../resources/js/cakes.js#L3)
- [routes `routes`](../../../routes.md) · exact · runs `GET /api/cakes` · [`routes/api.php:6`](../../../../../../../routes/api.php#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pake_Pc_Pontroller_T2ephp["PHP file CakeController.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources -.-> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pake_Pc_Pontroller_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pake_Pc_Pontroller_T2ephp --> php_app___Aroot__resources
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pake_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pc_Pake_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
