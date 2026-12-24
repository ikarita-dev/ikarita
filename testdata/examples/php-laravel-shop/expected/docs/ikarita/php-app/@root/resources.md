---
type: Part
title: "folder resources"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `shop`](../@root.md) › folder `resources`

# folder `resources`

- Kind: folder
- Code: [`resources/js/app.js`](../../../../resources/js/app.js)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](app.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/OrderController.php:16`](../../../../app/Http/Controllers/OrderController.php#L16)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources["folder resources"]:::this
  php_app___Aroot__app["folder app"]
  php_app___Aroot__app --> php_app___Aroot__resources
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources ["folder resources"]
    php_app___Aroot__resources__js["browser code js"]
    php_app___Aroot__resources__views["templates views"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources__views
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `resources/js`](resources/js.md) · No description yet. · uses 0, used by 0
- [templates `resources/views`](resources/views.md) · Templates: files `1 .php`. · uses 0, used by 1
