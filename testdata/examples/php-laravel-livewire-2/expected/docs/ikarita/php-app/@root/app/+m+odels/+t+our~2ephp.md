---
type: Part
title: "PHP file app/Models/Tour.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `harbour-tours`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Tour.php`

# PHP file `app/Models/Tour.php`

- Kind: PHP file
- Code: [`app/Models/Tour.php`](../../../../../../app/Models/Tour.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PHP file `app/Models/Boat.php`](+b+oat~2ephp.md) · exact · class `App\Models\Boat` · [`app/Models/Tour.php:11`](../../../../../../app/Models/Tour.php#L11)

## Used by

- [PHP file `app/Models/Boat.php`](+b+oat~2ephp.md) · exact · class `App\Models\Tour` · [`app/Models/Boat.php:11`](../../../../../../app/Models/Boat.php#L11)
- [folder `app/Http`](../+h+ttp.md) · exact · 3 relations of parts inside · [`app/Http/Livewire/Tours/Change.php:5`](../../../../../../app/Http/Livewire/Tours/Change.php#L5)

## Addresses to check

- `/`, `/tours`, `/tours/{id}`, approximate: `/tours/new`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp["PHP file Boat.php"]
  php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp["PHP file Tour.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp --> php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp
  php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp --> php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
