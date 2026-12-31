---
type: Part
title: "folder app/Http/Livewire/Tours"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `harbour-tours`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Livewire components `app/Http/Livewire`](../+l+ivewire.md) › folder `app/Http/Livewire/Tours`

# folder `app/Http/Livewire/Tours`

- Kind: folder
- Code: [`app/Http/Livewire/Tours/Change.php`](../../../../../../../app/Http/Livewire/Tours/Change.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /tours` · [PHP file `app/Http/Livewire/Tours/Overview.php`](+t+ours/+o+verview~2ephp.md) · [`app/Http/Livewire/Tours/Overview.php:10`](../../../../../../../app/Http/Livewire/Tours/Overview.php#L10)
- REST `GET /tours/new` · [PHP file `app/Http/Livewire/Tours/Create.php`](+t+ours/+c+reate~2ephp.md) · [`app/Http/Livewire/Tours/Create.php:95`](../../../../../../../app/Http/Livewire/Tours/Create.php#L95)
- REST `GET /tours/{id}` · [PHP file `app/Http/Livewire/Tours/Change.php`](+t+ours/+c+hange~2ephp.md) · [`app/Http/Livewire/Tours/Change.php:11`](../../../../../../../app/Http/Livewire/Tours/Change.php#L11)
- Page `livewire/tours/form.blade.php` · [PHP file `app/Http/Livewire/Tours/Create.php`](+t+ours/+c+reate~2ephp.md) · [`resources/views/livewire/tours/form.blade.php`](../../../../../../../resources/views/livewire/tours/form.blade.php)
- Page `livewire/tours/overview.blade.php` · [PHP file `app/Http/Livewire/Tours/Overview.php`](+t+ours/+o+verview~2ephp.md) · [`resources/views/livewire/tours/overview.blade.php`](../../../../../../../resources/views/livewire/tours/overview.blade.php)

## Uses

- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 4 relations of parts inside · [`app/Http/Livewire/Tours/Change.php:5`](../../../../../../../app/Http/Livewire/Tours/Change.php#L5)
- [templates `resources/views`](../../../resources-views.md) · exact · 2 relations of parts inside · [`app/Http/Livewire/Tours/Create.php:97`](../../../../../../../app/Http/Livewire/Tours/Create.php#L97)

Indirect: 1 more part, through the parts above.

## Used by

- [routes `routes`](../../../routes.md) · exact · 3 relations of parts inside · [`routes/web.php:11`](../../../../../../../routes/web.php#L11)
- [templates `resources/views`](../../../resources-views.md) · exact · 1 relation of a part inside · [`resources/views/harbour.blade.php:4`](../../../../../../../resources/views/harbour.blade.php#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours["folder Tours"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours
  php_app___Aroot__resources_views --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 3 related parts outside and 10 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours ["folder Tours"]
    php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp["PHP file Change.php"]
    php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp["PHP file Create.php"]
    php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp["PHP file Overview.php"]
  end
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp
  php_app___Aroot__resources_views --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Po_Pverview_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Livewire/Tours/Change.php`](+t+ours/+c+hange~2ephp.md) · No description yet. · uses 2, used by 1
- [PHP file `app/Http/Livewire/Tours/Overview.php`](+t+ours/+o+verview~2ephp.md) · No description yet. · uses 2, used by 2

### Row 2

- [PHP file `app/Http/Livewire/Tours/Create.php`](+t+ours/+c+reate~2ephp.md) · No description yet. · uses 2, used by 2
