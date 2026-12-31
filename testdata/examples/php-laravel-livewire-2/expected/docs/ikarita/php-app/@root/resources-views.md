---
type: Part
title: "templates resources/views"
description: "Templates: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `harbour-tours`](../@root.md) › templates `resources/views`

# templates `resources/views`

- Kind: templates
- Code: [`resources/views/`](../../../../resources/views/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · exact · 2 relations of parts inside · [`resources/views/harbour.blade.php:3`](../../../../resources/views/harbour.blade.php#L3)

## Used by

- [folder `app`](app.md) · exact · 3 relations of parts inside · [`app/Http/Livewire/Boats/Departures.php:12`](../../../../app/Http/Livewire/Boats/Departures.php#L12)
- [routes `routes`](routes.md) · exact · shows `harbour.blade.php` · [`routes/web.php:8`](../../../../routes/web.php#L8)

## Addresses to check

- `harbour.blade.php`: `/`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]
  php_app___Aroot__routes["routes routes"]
  php_app___Aroot__resources_views["templates resources/views"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__resources_views
  php_app___Aroot__resources_views --> php_app___Aroot__app
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources_views ["templates resources/views"]
    php_app___Aroot__resources_views__livewire["templates livewire"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources_views__livewire
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `resources/views/livewire`](resources-views/livewire.md) · Templates: files `3 .php`. · uses 0, used by 1
