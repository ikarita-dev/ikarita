---
type: Part
title: "templates resources/views/shows"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `theatre`](../../@root.md) › [templates `resources/views`](../resources-views.md) › templates `resources/views/shows`

# templates `resources/views/shows`

- Kind: templates
- Code: [`resources/views/shows/`](../../../../../resources/views/shows/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../app.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/ShowController.php:22`](../../../../../app/Http/Controllers/ShowController.php#L22)

## Addresses to check

- `index.blade.php`: `/`
- `show.blade.php`: `/shows/{show}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__resources_views__shows["templates shows"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources_views__shows
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
