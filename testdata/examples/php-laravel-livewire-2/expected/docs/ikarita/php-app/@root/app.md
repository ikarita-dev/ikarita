---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `harbour-tours`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/Http/Livewire/Boats/Departures.php`](../../../../app/Http/Livewire/Boats/Departures.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /tours` · [PHP file `app/Http/Livewire/Tours/Overview.php`](app/+h+ttp/+l+ivewire/+t+ours/+o+verview~2ephp.md) · [`app/Http/Livewire/Tours/Overview.php:10`](../../../../app/Http/Livewire/Tours/Overview.php#L10)
- REST `GET /tours/new` · [PHP file `app/Http/Livewire/Tours/Create.php`](app/+h+ttp/+l+ivewire/+t+ours/+c+reate~2ephp.md) · [`app/Http/Livewire/Tours/Create.php:95`](../../../../app/Http/Livewire/Tours/Create.php#L95)
- REST `GET /tours/{id}` · [PHP file `app/Http/Livewire/Tours/Change.php`](app/+h+ttp/+l+ivewire/+t+ours/+c+hange~2ephp.md) · [`app/Http/Livewire/Tours/Change.php:11`](../../../../app/Http/Livewire/Tours/Change.php#L11)
- Page `livewire/boats/departures.blade.php` · [PHP file `app/Http/Livewire/Boats/Departures.php`](app/+h+ttp/+l+ivewire/+b+oats/+d+epartures~2ephp.md) · [`resources/views/livewire/boats/departures.blade.php`](../../../../resources/views/livewire/boats/departures.blade.php)
- Page `livewire/tours/form.blade.php` · [PHP file `app/Http/Livewire/Tours/Create.php`](app/+h+ttp/+l+ivewire/+t+ours/+c+reate~2ephp.md) · [`resources/views/livewire/tours/form.blade.php`](../../../../resources/views/livewire/tours/form.blade.php)
- Page `livewire/tours/overview.blade.php` · [PHP file `app/Http/Livewire/Tours/Overview.php`](app/+h+ttp/+l+ivewire/+t+ours/+o+verview~2ephp.md) · [`resources/views/livewire/tours/overview.blade.php`](../../../../resources/views/livewire/tours/overview.blade.php)

## Uses

- [templates `resources/views`](resources-views.md) · exact · 3 relations of parts inside · [`app/Http/Livewire/Boats/Departures.php:12`](../../../../app/Http/Livewire/Boats/Departures.php#L12)

## Used by

- [routes `routes`](routes.md) · exact · 3 relations of parts inside · [`routes/web.php:11`](../../../../routes/web.php#L11)
- [templates `resources/views`](resources-views.md) · exact · 2 relations of parts inside · [`resources/views/harbour.blade.php:3`](../../../../resources/views/harbour.blade.php#L3)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::this
  php_app___Aroot__routes["routes routes"]
  php_app___Aroot__resources_views["templates resources/views"]
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app
  php_app___Aroot__resources_views --> php_app___Aroot__app
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  subgraph php_app___Aroot__app ["folder app"]
    php_app___Aroot__app___Ph_Pttp["folder Http"]
    php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
  end
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp
  php_app___Aroot__resources_views --> php_app___Aroot__app___Ph_Pttp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Http`](app/+h+ttp.md) · No description yet. · uses 2, used by 2

### Row 2

- [Eloquent models `app/Models`](app/+m+odels.md) · No description yet. · uses 0, used by 1
