---
type: Part
title: "PHP file app/Models/Boat.php"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `harbour-tours`](../../../@root.md) › [folder `app`](../../app.md) › [Eloquent models `app/Models`](../+m+odels.md) › PHP file `app/Models/Boat.php`

# PHP file `app/Models/Boat.php`

- Kind: PHP file
- Code: [`app/Models/Boat.php`](../../../../../../app/Models/Boat.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [PHP file `app/Models/Tour.php`](+t+our~2ephp.md) · exact · class `App\Models\Tour` · [`app/Models/Boat.php:11`](../../../../../../app/Models/Boat.php#L11)

## Used by

- [PHP file `app/Models/Tour.php`](+t+our~2ephp.md) · exact · class `App\Models\Boat` · [`app/Models/Tour.php:11`](../../../../../../app/Models/Tour.php#L11)
- [folder `app/Http`](../+h+ttp.md) · exact · 2 relations of parts inside · [`app/Http/Livewire/Boats/Departures.php:5`](../../../../../../app/Http/Livewire/Boats/Departures.php#L5)

## Addresses to check

- `/`, `/tours/new`, `/tours/{id}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp["PHP file Boat.php"]:::this
  php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp["PHP file Tour.php"]
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp --> php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp
  php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp --> php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
