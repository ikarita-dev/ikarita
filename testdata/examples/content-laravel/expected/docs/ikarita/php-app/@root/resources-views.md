---
type: Part
title: "templates resources/views"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `recipes`](../@root.md) › templates `resources/views`

# templates `resources/views`

- Kind: templates
- Code: [`resources/views/recipes/index.blade.php`](../../../../resources/views/recipes/index.blade.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](app.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:18`](../../../../app/Http/Controllers/RecipeController.php#L18)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]
  php_app___Aroot__resources_views["templates resources/views"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources_views
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources_views ["templates resources/views"]
    php_app___Aroot__resources_views__recipes["templates recipes"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources_views__recipes
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `resources/views/recipes`](resources-views/recipes.md) · Templates: files `2 .php`. · uses 0, used by 1
