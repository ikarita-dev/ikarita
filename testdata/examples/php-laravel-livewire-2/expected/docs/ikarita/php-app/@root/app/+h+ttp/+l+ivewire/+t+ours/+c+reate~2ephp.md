---
type: Part
title: "PHP file app/Http/Livewire/Tours/Create.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [Laravel app `harbour-tours`](../../../../../@root.md) › [folder `app`](../../../../app.md) › [folder `app/Http`](../../../+h+ttp.md) › [Livewire components `app/Http/Livewire`](../../+l+ivewire.md) › [folder `app/Http/Livewire/Tours`](../+t+ours.md) › PHP file `app/Http/Livewire/Tours/Create.php`

# PHP file `app/Http/Livewire/Tours/Create.php`

- Kind: PHP file
- Code: [`app/Http/Livewire/Tours/Create.php`](../../../../../../../../app/Http/Livewire/Tours/Create.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /tours/new` · [`app/Http/Livewire/Tours/Create.php:95`](../../../../../../../../app/Http/Livewire/Tours/Create.php#L95)
- Page `livewire/tours/form.blade.php` · [`resources/views/livewire/tours/form.blade.php`](../../../../../../../../resources/views/livewire/tours/form.blade.php)

## Uses

- [Eloquent models `app/Models`](../../../+m+odels.md) · exact · 2 relations of parts inside · [`app/Http/Livewire/Tours/Create.php:5`](../../../../../../../../app/Http/Livewire/Tours/Create.php#L5)
- [templates `resources/views`](../../../../resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Livewire/Tours/Create.php:97`](../../../../../../../../app/Http/Livewire/Tours/Create.php#L97)

Indirect: 1 more part, through the parts above.

## Used by

- [PHP file `app/Http/Livewire/Tours/Change.php`](+c+hange~2ephp.md) · exact · class `App\Http\Livewire\Tours\Create` · [`app/Http/Livewire/Tours/Change.php:7`](../../../../../../../../app/Http/Livewire/Tours/Change.php#L7)
- [routes `routes`](../../../../routes.md) · exact · runs `GET /tours/new` · [`routes/web.php:10`](../../../../../../../../routes/web.php#L10)

## Addresses to check

- `/tours/new`, `/tours/{id}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp["PHP file Change.php"]
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp["PHP file Create.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
