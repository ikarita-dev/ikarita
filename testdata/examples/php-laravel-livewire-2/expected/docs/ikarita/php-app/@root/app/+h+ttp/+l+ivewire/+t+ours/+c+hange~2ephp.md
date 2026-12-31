---
type: Part
title: "PHP file app/Http/Livewire/Tours/Change.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../../README.md) › [Laravel app `harbour-tours`](../../../../../@root.md) › [folder `app`](../../../../app.md) › [folder `app/Http`](../../../+h+ttp.md) › [Livewire components `app/Http/Livewire`](../../+l+ivewire.md) › [folder `app/Http/Livewire/Tours`](../+t+ours.md) › PHP file `app/Http/Livewire/Tours/Change.php`

# PHP file `app/Http/Livewire/Tours/Change.php`

- Kind: PHP file
- Code: [`app/Http/Livewire/Tours/Change.php`](../../../../../../../../app/Http/Livewire/Tours/Change.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /tours/{id}` · [`app/Http/Livewire/Tours/Change.php:11`](../../../../../../../../app/Http/Livewire/Tours/Change.php#L11)

## Uses

- [PHP file `app/Http/Livewire/Tours/Create.php`](+c+reate~2ephp.md) · exact · class `App\Http\Livewire\Tours\Create` · [`app/Http/Livewire/Tours/Change.php:7`](../../../../../../../../app/Http/Livewire/Tours/Change.php#L7)
- [Eloquent models `app/Models`](../../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Livewire/Tours/Change.php:5`](../../../../../../../../app/Http/Livewire/Tours/Change.php#L5)

Indirect: 2 more parts, through the parts above.

## Used by

- [routes `routes`](../../../../routes.md) · exact · runs `GET /tours/{id}` · [`routes/web.php:11`](../../../../../../../../routes/web.php#L11)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp["PHP file Change.php"]:::this
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp["PHP file Create.php"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Preate_T2ephp
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pt_Pours___Pc_Phange_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
