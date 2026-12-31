---
type: Part
title: "folder app/Http/Livewire/Boats"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `harbour-tours`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Livewire components `app/Http/Livewire`](../+l+ivewire.md) › folder `app/Http/Livewire/Boats`

# folder `app/Http/Livewire/Boats`

- Kind: folder
- Code: [`app/Http/Livewire/Boats/Departures.php`](../../../../../../../app/Http/Livewire/Boats/Departures.php)

## What it does

No description yet.

## Entry points and pages

- Page `livewire/boats/departures.blade.php` · [PHP file `app/Http/Livewire/Boats/Departures.php`](+b+oats/+d+epartures~2ephp.md) · [`resources/views/livewire/boats/departures.blade.php`](../../../../../../../resources/views/livewire/boats/departures.blade.php)

## Uses

- [Eloquent models `app/Models`](../../+m+odels.md) · exact · 1 relation of a part inside · [`app/Http/Livewire/Boats/Departures.php:5`](../../../../../../../app/Http/Livewire/Boats/Departures.php#L5)
- [templates `resources/views`](../../../resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Livewire/Boats/Departures.php:12`](../../../../../../../app/Http/Livewire/Boats/Departures.php#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [templates `resources/views`](../../../resources-views.md) · exact · 1 relation of a part inside · [`resources/views/harbour.blade.php:3`](../../../../../../../resources/views/harbour.blade.php#L3)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats["folder Boats"]:::this
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats --> php_app___Aroot__resources_views
  php_app___Aroot__resources_views --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__app___Pm_Podels["Eloquent models Models"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats ["folder Boats"]
    php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats___Pd_Pepartures_T2ephp["PHP file Departures.php"]
  end
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats___Pd_Pepartures_T2ephp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats___Pd_Pepartures_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__resources_views --> php_app___Aroot__app___Ph_Pttp___Pl_Pivewire___Pb_Poats___Pd_Pepartures_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Livewire/Boats/Departures.php`](+b+oats/+d+epartures~2ephp.md) · No description yet. · uses 2, used by 1
