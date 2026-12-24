---
type: Part
title: "templates resources/views/recipes"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `recipes`](../../@root.md) › [templates `resources/views`](../resources-views.md) › templates `resources/views/recipes`

# templates `resources/views/recipes`

- Kind: templates
- Code: [`resources/views/recipes/`](../../../../../resources/views/recipes/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../app.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:18`](../../../../../app/Http/Controllers/RecipeController.php#L18)

## Addresses to check

- `index.blade.php`: `/recipes`
- `show.blade.php`: `/recipes/{name}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__resources_views__recipes["templates recipes"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources_views__recipes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
