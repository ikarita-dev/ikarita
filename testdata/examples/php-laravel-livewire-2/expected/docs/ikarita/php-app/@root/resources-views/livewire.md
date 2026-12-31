---
type: Part
title: "templates resources/views/livewire"
description: "Templates: files `3 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `harbour-tours`](../../@root.md) › [templates `resources/views`](../resources-views.md) › templates `resources/views/livewire`

# templates `resources/views/livewire`

- Kind: templates
- Code: [`resources/views/livewire/`](../../../../../resources/views/livewire/)

## What it does

- Files: `3 .php`
- Folders: `boats, tours`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../app.md) · exact · 3 relations of parts inside · [`app/Http/Livewire/Boats/Departures.php:12`](../../../../../app/Http/Livewire/Boats/Departures.php#L12)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__resources_views__livewire["templates livewire"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources_views__livewire
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources_views__livewire ["templates livewire"]
    php_app___Aroot__resources_views__livewire__boats["templates boats"]
    php_app___Aroot__resources_views__livewire__tours["templates tours"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources_views__livewire__boats
  php_app___Aroot__app --> php_app___Aroot__resources_views__livewire__tours
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `resources/views/livewire/boats`](livewire/boats.md) · Templates: files `1 .php`. · uses 0, used by 1
- [templates `resources/views/livewire/tours`](livewire/tours.md) · Templates: files `2 .php`. · uses 0, used by 1
