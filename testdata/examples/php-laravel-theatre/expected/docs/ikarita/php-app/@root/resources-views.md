---
type: Part
title: "templates resources/views"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `theatre`](../@root.md) › templates `resources/views`

# templates `resources/views`

- Kind: templates
- Code: [`resources/views/`](../../../../resources/views/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](app.md) · exact · 4 relations of parts inside · [`app/Http/Controllers/AccountController.php:17`](../../../../app/Http/Controllers/AccountController.php#L17)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `about.blade.php`: `/about`
- `account.blade.php`: `/account`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]
  php_app___Aroot__resources_views["templates resources/views"]:::this
  php_app___Aroot__app --> php_app___Aroot__resources_views
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources_views ["templates resources/views"]
    php_app___Aroot__resources_views__shows["templates shows"]
    php_app___Aroot__resources_views__tickets["templates tickets"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources_views__shows
  php_app___Aroot__app --> php_app___Aroot__resources_views__tickets
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `resources/views/shows`](resources-views/shows.md) · Templates: files `2 .php`. · uses 0, used by 1
- [templates `resources/views/tickets`](resources-views/tickets.md) · Templates: files `1 .php`. · uses 0, used by 1
