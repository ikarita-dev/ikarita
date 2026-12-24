---
type: Part
title: "templates resources/views/cakes"
description: "Templates: files `5 .php`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `bakery`](../../../@root.md) › [folder `resources`](../../resources.md) › [templates `resources/views`](../views.md) › templates `resources/views/cakes`

# templates `resources/views/cakes`

- Kind: templates
- Code: [`resources/views/cakes/`](../../../../../../resources/views/cakes/)

## What it does

- Files: `5 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../../app.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/CakeController.php:20`](../../../../../../app/Http/Controllers/CakeController.php#L20)

## Addresses to check

- `form.blade.php`: `/cakes/create`, `/cakes/{cake}/edit`
- `gone.blade.php`: `/cakes/{cake}`
- `old.blade.php`: `/api/cakes/{cake}`, `/cakes/{cake}`
- `show.blade.php`: `/api/cakes/{cake}`, `/cakes/{cake}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__resources__views__cakes["templates cakes"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources__views__cakes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
