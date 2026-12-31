---
type: Part
title: "Laravel app harbour-tours"
description: "A small shop for boat tours, with forms of Livewire 2."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `harbour-tours`

# Laravel app `harbour-tours`

- Kind: Laravel app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `laravel/framework`, `livewire/livewire`

## What it does

The `description` in `composer.json`: A small shop for boat tours, with forms of Livewire 2.

Not on the map: 1 script.

## Entry points and pages

- REST `GET /` · [routes `routes`](@root/routes.md) · [`routes/web.php:8`](../../../routes/web.php#L8)
- REST `GET /tours` · [PHP file `app/Http/Livewire/Tours/Overview.php`](@root/app/+h+ttp/+l+ivewire/+t+ours/+o+verview~2ephp.md) · [`app/Http/Livewire/Tours/Overview.php:10`](../../../app/Http/Livewire/Tours/Overview.php#L10)
- REST `GET /tours/new` · [PHP file `app/Http/Livewire/Tours/Create.php`](@root/app/+h+ttp/+l+ivewire/+t+ours/+c+reate~2ephp.md) · [`app/Http/Livewire/Tours/Create.php:95`](../../../app/Http/Livewire/Tours/Create.php#L95)
- REST `GET /tours/{id}` · [PHP file `app/Http/Livewire/Tours/Change.php`](@root/app/+h+ttp/+l+ivewire/+t+ours/+c+hange~2ephp.md) · [`app/Http/Livewire/Tours/Change.php:11`](../../../app/Http/Livewire/Tours/Change.php#L11)
- Page `harbour.blade.php` · [routes `routes`](@root/routes.md) · [`resources/views/harbour.blade.php`](../../../resources/views/harbour.blade.php)
- Page `livewire/boats/departures.blade.php` · [PHP file `app/Http/Livewire/Boats/Departures.php`](@root/app/+h+ttp/+l+ivewire/+b+oats/+d+epartures~2ephp.md) · [`resources/views/livewire/boats/departures.blade.php`](../../../resources/views/livewire/boats/departures.blade.php)
- Page `livewire/tours/form.blade.php` · [PHP file `app/Http/Livewire/Tours/Create.php`](@root/app/+h+ttp/+l+ivewire/+t+ours/+c+reate~2ephp.md) · [`resources/views/livewire/tours/form.blade.php`](../../../resources/views/livewire/tours/form.blade.php)
- Page `livewire/tours/overview.blade.php` · [PHP file `app/Http/Livewire/Tours/Overview.php`](@root/app/+h+ttp/+l+ivewire/+t+ours/+o+verview~2ephp.md) · [`resources/views/livewire/tours/overview.blade.php`](../../../resources/views/livewire/tours/overview.blade.php)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 4 relations.

```mermaid
flowchart TB
  subgraph php_app___Aroot ["Laravel app harbour-tours · website"]
    php_app___Aroot__app["folder app"]
    php_app___Aroot__routes["routes routes"]
    php_app___Aroot__resources_views["templates resources/views"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app
  php_app___Aroot__routes --> php_app___Aroot__resources_views
  php_app___Aroot__resources_views --> php_app___Aroot__app
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `routes`](@root/routes.md) · Routes. · uses 2, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 1, used by 2
- [templates `resources/views`](@root/resources-views.md) · Templates: files `1 .php`. · uses 1, used by 2
