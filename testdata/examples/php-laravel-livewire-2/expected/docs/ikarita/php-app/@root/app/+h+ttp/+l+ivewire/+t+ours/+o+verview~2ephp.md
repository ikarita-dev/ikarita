---
type: Part
title: "PHP file app/Http/Livewire/Tours/Overview.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [Laravel app `harbour-tours`](../../../../../@root.md) › [folder `app`](../../../../app.md) › [folder `app/Http`](../../../+h+ttp.md) › [Livewire components `app/Http/Livewire`](../../+l+ivewire.md) › [folder `app/Http/Livewire/Tours`](../+t+ours.md) › PHP file `app/Http/Livewire/Tours/Overview.php`

# PHP file `app/Http/Livewire/Tours/Overview.php`

- Kind: PHP file
- Code: [`app/Http/Livewire/Tours/Overview.php`](../../../../../../../../app/Http/Livewire/Tours/Overview.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /tours` · [`app/Http/Livewire/Tours/Overview.php:10`](../../../../../../../../app/Http/Livewire/Tours/Overview.php#L10)
- Page `livewire/tours/overview.blade.php` · [`resources/views/livewire/tours/overview.blade.php`](../../../../../../../../resources/views/livewire/tours/overview.blade.php)

## Uses

- [Eloquent models `app/Models`](../../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Livewire/Tours/Overview.php:5`](../../../../../../../../app/Http/Livewire/Tours/Overview.php#L5)
- [templates `resources/views`](../../../../resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Livewire/Tours/Overview.php:12`](../../../../../../../../app/Http/Livewire/Tours/Overview.php#L12)

## Used by

- [routes `routes`](../../../../routes.md) · exact · runs `GET /tours` · [`routes/web.php:9`](../../../../../../../../routes/web.php#L9)
- [templates `resources/views`](../../../../resources-views.md) · exact · includes `tours.overview` · [`resources/views/harbour.blade.php:4`](../../../../../../../../resources/views/harbour.blade.php#L4)

Indirect: 2 more parts, through the parts above.

## Addresses to check

- `/`, `/tours`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp["PHP file Overview.php"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp
  php_app___Aroot__resources_views --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
