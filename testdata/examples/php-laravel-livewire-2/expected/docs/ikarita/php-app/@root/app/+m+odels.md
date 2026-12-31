---
type: Part
title: "Eloquent models app/Models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `harbour-tours`](../../@root.md) › [folder `app`](../app.md) › Eloquent models `app/Models`

# Eloquent models `app/Models`

- Kind: Eloquent models
- Code: [`app/Models/Boat.php`](../../../../../app/Models/Boat.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app/Http`](+h+ttp.md) · exact · 5 relations of parts inside · [`app/Http/Livewire/Boats/Departures.php:5`](../../../../../app/Http/Livewire/Boats/Departures.php#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::this
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 4 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  subgraph php_app___Aroot__app___Pm_Podels ["Eloquent models Models"]
    php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp["PHP file Boat.php"]
    php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp["PHP file Tour.php"]
  end
  php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp --> php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp
  php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp --> php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pb_Poat_T2ephp
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels___Pt_Pour_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Models/Boat.php`](+m+odels/+b+oat~2ephp.md) · No description yet. · uses 1, used by 2

### Row 2

- [PHP file `app/Models/Tour.php`](+m+odels/+t+our~2ephp.md) · No description yet. · uses 1, used by 2
